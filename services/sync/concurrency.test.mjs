import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {readFile} from "node:fs/promises";
import {setTimeout as delay} from "node:timers/promises";

const psql = process.argv[2] ?? "psql";
const id = n => "00000000-0000-4000-8000-" + String(n).padStart(12, "0");

function query(sql, application = "eyrax-concurrency-observer") {
    return new Promise((resolve, reject) => {
        const child = spawn(psql, ["-X", "-qAt", "-v", "ON_ERROR_STOP=1"], {
            env: {...process.env, PGAPPNAME: application},
        });
        let output = "", errors = "";
        child.stdout.setEncoding("utf8").on("data", chunk => { output += chunk; });
        child.stderr.setEncoding("utf8").on("data", chunk => { errors += chunk; });
        child.stdin.on("error", reject);
        child.on("error", reject);
        child.on("close", code => code === 0 ? resolve(output.trim()) : reject(new Error(errors)));
        child.stdin.end(sql);
    });
}

const push = (device, operation) => `SELECT outcome || ':' || revision
    FROM eyrax_sync.push('${id(2)}','${id(device)}','${id(1)}','${id(operation)}',0,decode('abcd','hex'));`;

// Run only against a fresh, isolated database with a migration administrator.
for (const file of ["001_replica.sql", "002_pull.sql", "003_roles.sql"]) {
    await query(await readFile(new URL(file, import.meta.url), "utf8"));
}
await query(`INSERT INTO eyrax_sync.vaults (id,owner_id) VALUES ('${id(1)}','${id(2)}');
INSERT INTO eyrax_sync.devices (id,owner_id) VALUES ('${id(3)}','${id(2)}'), ('${id(4)}','${id(2)}');`);

const writer = spawn(psql, ["-X", "-qAt", "-v", "ON_ERROR_STOP=1"], {
    env: {...process.env, PGAPPNAME: "eyrax-concurrency-first"},
});
let output = "", errors = "";
writer.stdout.setEncoding("utf8").on("data", chunk => { output += chunk; });
writer.stderr.setEncoding("utf8").on("data", chunk => { errors += chunk; });
writer.stdin.on("error", error => { errors += error.message; });
writer.on("error", error => { errors += error.message; });
const closed = new Promise(resolve => writer.on("close", resolve));
let second;
try {
    writer.stdin.write(`SET ROLE eyrax_sync_api; BEGIN; ${push(3,7)}\n`);
    for (let i = 0; i < 100 && !output.includes("applied:1") && !errors; i++) await delay(100);
    assert.match(output, /applied:1/, errors);
    second = query(`SET ROLE eyrax_sync_api; SET statement_timeout='20s'; ${push(4,8)}`, "eyrax-concurrency-second");
    // Attach a rejection handler while the observer waits for the lock.
    second.catch(() => {});
    let blocked = false;
    for (let i = 0; i < 50 && !blocked; i++) {
        blocked = await query(`SELECT EXISTS (
            SELECT 1 FROM pg_stat_activity waiter JOIN pg_stat_activity holder
              ON holder.pid = ANY(pg_blocking_pids(waiter.pid))
            WHERE waiter.application_name = 'eyrax-concurrency-second'
              AND holder.application_name = 'eyrax-concurrency-first'
        );`) === "t";
        if (!blocked) await delay(100);
    }
    assert.ok(blocked, "the second device must wait for the first transaction");
    writer.stdin.end("COMMIT;\n");
    assert.equal(await closed, 0, errors);
    assert.equal(await second, "stale_revision:1");
    assert.equal(await query(`SET ROLE eyrax_sync_api; ${push(3,7)}`), "replayed:1");
    assert.equal(await query("SELECT count(*) FROM eyrax_sync.operations;"), "1");
    console.log("PASS: lock observed, one commit, one conflict, identical retry.");
} finally {
    writer.kill();
    if (second) await second.catch(() => {});
}
