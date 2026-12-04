import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const {PGlite} = await import(process.argv[2] ?? "@electric-sql/pglite");
const db = new PGlite();
const id = n => "00000000-0000-4000-8000-" + String(n).padStart(12, "0");
try {
    await db.exec(await readFile(new URL("001_replica.sql", import.meta.url), "utf8"));
    await db.exec(await readFile(new URL("002_pull.sql", import.meta.url), "utf8"));
    await db.exec(await readFile(new URL("003_roles.sql", import.meta.url), "utf8"));
    await db.exec(await readFile(new URL("004_devices.sql", import.meta.url), "utf8"));
    await db.query("INSERT INTO eyrax_sync.vaults (id,owner_id) VALUES ($1,$2)", [id(1),id(2)]);
    await db.query("INSERT INTO eyrax_sync.devices (id,owner_id) VALUES ($1,$2),($3,$2),($4,$5)",
        [id(3),id(2),id(4),id(5),id(6)]);
    async function push(device, owner, op, base, bytes = "abcd") {
        const {rows} = await db.query("SELECT * FROM eyrax_sync.push($1,$2,$3,$4,$5,decode($6,'hex'))",
            [id(owner),id(device),id(1),id(op),base,bytes]);
        return [rows[0].outcome, rows[0].revision == null ? null : Number(rows[0].revision)];
    }
    assert.deepEqual(await push(5,6,7,0), ["not_found",null]);
    assert.deepEqual(await push(5,2,7,0), ["unauthorized",null]);
    assert.deepEqual(await push(3,2,7,0,""), ["invalid",null]);
    assert.deepEqual(await push(3,2,7,0,"aa".repeat(1048577)), ["too_large",null]);
    assert.deepEqual(await push(3,2,7,0), ["applied",1]);
    assert.deepEqual(await push(4,2,8,0), ["stale_revision",1]);
    assert.deepEqual(await push(4,2,8,1), ["applied",2]);
    assert.deepEqual(await push(3,2,7,0), ["replayed",1]);
    assert.deepEqual(await push(3,2,7,0,"0123"), ["operation_id_reused",2]);
    await db.query("UPDATE eyrax_sync.devices SET revoked_at=now() WHERE id=$1",[id(3)]);
    assert.deepEqual(await push(3,2,7,0), ["unauthorized",null]);
    const {rows} = await db.query("SELECT revision, encode(envelope,'hex') AS envelope FROM eyrax_sync.operations ORDER BY revision");
    assert.deepEqual(rows.map(row => [Number(row.revision), row.envelope]), [[1,"abcd"],[2,"abcd"]]);
    async function pull(device, owner, after, limit) {
        const {rows} = await db.query(
            "SELECT outcome, revision, next_revision, encode(envelope,'hex') AS bytes FROM eyrax_sync.pull($1,$2,$3,$4,$5)",
            [id(owner), id(device), id(1), after, limit]);
        return rows.map(({outcome, revision, next_revision, bytes}) =>
            [outcome, revision == null ? null : Number(revision), next_revision == null ? null : Number(next_revision), bytes]);
    }
    assert.deepEqual(await pull(4,2,0,1), [["ok",1,1,"abcd"]]);
    assert.deepEqual(await pull(4,2,1,1), [["ok",2,null,"abcd"]]);
    assert.deepEqual(await pull(4,2,0,2), [["ok",1,null,"abcd"],["ok",2,null,"abcd"]]);
    assert.deepEqual(await pull(4,2,2,1), [["empty",null,null,null]]);
    assert.deepEqual(await pull(4,2,3,1), [["invalid",null,null,null]]);
    assert.deepEqual(await pull(4,2,0,101), [["invalid",null,null,null]]);
    assert.deepEqual(await pull(3,2,0,1), [["unauthorized",null,null,null]]);
    assert.deepEqual(await pull(5,6,0,1), [["not_found",null,null,null]]);
    await db.exec("SET ROLE eyrax_sync_api");
    try {
        assert.deepEqual(await push(4,2,9,2), ["applied",3]);
        assert.deepEqual(await pull(4,2,2,1), [["ok",3,null,"abcd"]]);
        assert.deepEqual(await pull(5,6,0,1), [["not_found",null,null,null]]);
        assert.deepEqual(await push(3,2,9,3), ["unauthorized",null]);
        for (const statement of [
            "SELECT * FROM eyrax_sync.operations",
            "UPDATE eyrax_sync.devices SET revoked_at = NULL",
            "DELETE FROM eyrax_sync.operations",
            "CREATE TABLE eyrax_sync.extra (id int)",
        ]) {
            await assert.rejects(db.query(statement), {code: "42501"});
        }
    } finally {
        await db.exec("RESET ROLE");
    }
    await db.exec("CREATE ROLE eyrax_sync_unprivileged NOLOGIN; SET ROLE eyrax_sync_unprivileged");
    try {
        await assert.rejects(pull(4,2,0,1), {code: "42501"});
        await assert.rejects(push(4,2,10,3), {code: "42501"});
    } finally {
        await db.exec("RESET ROLE");
    }
    const changeDevice = async (action, owner, device) => {
        const {rows} = await db.query(`SELECT eyrax_sync.${action}($1,$2) AS changed`, [id(owner), id(device)]);
        return rows[0].changed;
    };
    await db.exec("SET ROLE eyrax_sync_device_admin");
    assert.equal(await changeDevice("register_device", 2, 10), true);
    assert.equal(await changeDevice("register_device", 6, 10), false);
    assert.equal(await changeDevice("register_device", 6, 11), false);
    assert.equal(await changeDevice("revoke_device", 6, 10), false);
    await assert.rejects(pull(10,2,0,1), {code: "42501"});
    await db.exec("RESET ROLE; SET ROLE eyrax_sync_api");
    assert.deepEqual(await pull(10,2,3,1), [["empty",null,null,null]]);
    await assert.rejects(changeDevice("revoke_device", 2, 10), {code: "42501"});
    await db.exec("RESET ROLE; SET ROLE eyrax_sync_device_admin");
    assert.equal(await changeDevice("revoke_device", 2, 10), true);
    assert.equal(await changeDevice("register_device", 2, 10), false);
    await db.exec("RESET ROLE; SET ROLE eyrax_sync_api");
    assert.deepEqual(await pull(10,2,3,1), [["unauthorized",null,null,null]]);
    await db.exec("RESET ROLE");
    console.log("39 comprobaciones de sincronización pasaron.");
} finally {
    await db.close();
}
