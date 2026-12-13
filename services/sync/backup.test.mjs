// Ensayo de respaldo y restauración entre dos instancias PostgreSQL aisladas. Solo datos ficticios.
// Uso: node backup.test.mjs <carpeta bin de PostgreSQL> <carpeta de trabajo existente>
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {randomUUID} from "node:crypto";
import {mkdirSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {createServer} from "node:net";
import {join, resolve} from "node:path";

const [bin, work] = process.argv.slice(2).map(path => resolve(path));
const root = join(work, `pg-backup-${randomUUID()}`);
mkdirSync(root);
const password = randomUUID();
const id = n => "00000000-0000-4000-8000-" + String(n).padStart(12, "0");

function run(tool, args, {port = 5432, input, fails = false} = {}) {
    // stdio ignorado en pg_ctl: el servidor heredaría la tubería y spawnSync no terminaría.
    const done = spawnSync(join(bin, tool), args, {
        input, encoding: "utf8", timeout: 120000, windowsHide: true,
        stdio: tool.startsWith("pg_ctl") ? "ignore" : "pipe",
        env: {...process.env, PGHOST: "127.0.0.1", PGPORT: String(port), PGUSER: "postgres", PGPASSWORD: password, PGDATABASE: "postgres"},
    });
    if (done.error) throw done.error;
    assert.equal(done.status !== 0, fails, `${tool}: ${done.stderr}`);
    return fails ? done.stderr : done.stdout?.replaceAll("\r\n", "\n").trim();
}

const freePort = () => new Promise((ok, reject) => {
    const socket = createServer().on("error", reject).listen(0, "127.0.0.1", () => {
        const {port} = socket.address();
        socket.close(() => ok(port));
    });
});

const started = [];
async function cluster(name) {
    const data = join(root, name), secret = join(root, "pw"), port = await freePort();
    writeFileSync(secret, password);
    try {
        run("initdb.exe", ["-D", data, "-U", "postgres", "-A", "scram-sha-256", `--pwfile=${secret}`, "--no-locale", "-E", "UTF8"], {port});
    } finally { rmSync(secret); }
    started.push(data);
    run("pg_ctl.exe", ["-D", data, "-l", join(root, `${name}.log`), "-o", `-h 127.0.0.1 -p ${port}`, "-w", "start"], {port});
    return (input, options) => run("psql.exe", ["-Xq", "-At", "-v", "ON_ERROR_STOP=1"], {port, input, ...options, port});
}

const as = (role, sql) => `SET ROLE ${role}; ${sql}`;
const push = (device, operation, base, envelope) => as("eyrax_sync_api",
    `SELECT concat_ws(':', outcome, revision) FROM eyrax_sync.push('${id(2)}','${id(device)}','${id(1)}','${id(operation)}',${base},decode('${envelope}','hex'));`);
const pull = (device, after) => as("eyrax_sync_api",
    `SELECT concat_ws(':', outcome, revision, encode(envelope,'hex')) FROM eyrax_sync.pull('${id(2)}','${id(device)}','${id(1)}',${after},100);`);
const read = share => as("eyrax_sync_shares", `SELECT encode(eyrax_sync.read_share('${id(6)}','${id(share)}'),'hex');`);
const revokeDevice = device => as("eyrax_sync_device_admin", `SELECT eyrax_sync.revoke_device('${id(2)}','${id(device)}');`);
const revokeShare = share => as("eyrax_sync_shares", `SELECT eyrax_sync.revoke_share('${id(2)}','${id(share)}');`);
const contents = ["vaults", "devices", "operations", "shares"]
    .map(table => `SELECT '${table}', t::text FROM eyrax_sync.${table} t ORDER BY 2;`).join("\n");
// acldefault: la restauración deja implícito el permiso por defecto que el origen guarda escrito.
// Propietario, SECURITY DEFINER, search_path y permisos: perderlos al restaurar abriría o rompería el servicio.
const security = `SELECT proname, proowner::regrole, prosecdef, proconfig, (SELECT array_agg(a::text ORDER BY a::text) FROM unnest(coalesce(proacl, acldefault('f', proowner))) a)
FROM pg_proc WHERE pronamespace = 'eyrax_sync'::regnamespace ORDER BY 1;
SELECT relname, relowner::regrole, (SELECT array_agg(a::text ORDER BY a::text) FROM unnest(coalesce(relacl, acldefault('r', relowner))) a)
FROM pg_class WHERE relnamespace = 'eyrax_sync'::regnamespace AND relkind = 'r' ORDER BY 1;
SELECT nspowner::regrole, (SELECT array_agg(a::text ORDER BY a::text) FROM unnest(nspacl) a) FROM pg_namespace WHERE nspname = 'eyrax_sync';
SELECT conrelid::regclass::text, conname, pg_get_constraintdef(oid) FROM pg_constraint WHERE connamespace = 'eyrax_sync'::regnamespace ORDER BY 1, 2;`;

try {
    const source = await cluster("origen");
    for (const file of ["001_replica", "002_pull", "003_roles", "004_devices", "005_shares"])
        source(readFileSync(new URL(`${file}.sql`, import.meta.url), "utf8"));
    source(`INSERT INTO eyrax_sync.vaults(id, owner_id) VALUES ('${id(1)}','${id(2)}');
INSERT INTO eyrax_sync.devices(id, owner_id, revoked_at) VALUES ('${id(3)}','${id(2)}',NULL), ('${id(4)}','${id(2)}',NULL), ('${id(9)}','${id(2)}',now());`);
    assert.equal(source(push(3, 11, 0, "a1")), "applied:1");
    assert.equal(source(push(4, 12, 1, "a2")), "applied:2");
    for (const share of [21, 22])
        assert.equal(source(as("eyrax_sync_shares", `SELECT eyrax_sync.create_share('${id(2)}','${id(1)}','${id(share)}','${id(6)}',decode('c${share - 20}','hex'),now() + interval '1 day');`)), "t");
    assert.equal(source(revokeShare(22)), "t");

    const dump = join(root, "respaldo.dump"), sourcePort = source("SHOW port;");
    run("pg_dump.exe", ["-Fc", "-n", "eyrax_sync", "-f", dump], {port: sourcePort});
    const expected = source(contents), rules = source(security);

    // Actividad posterior al respaldo: se pierde al restaurarlo.
    assert.equal(source(push(3, 13, 2, "a3")), "applied:3");
    assert.equal(source(revokeDevice(4)), "t");
    assert.equal(source(revokeShare(21)), "t");

    const target = await cluster("destino"), port = target("SHOW port;");
    // pg_dump no incluye roles; sin ellos la restauración debe fallar completa, no a medias.
    run("pg_restore.exe", ["--exit-on-error", "--single-transaction", "-d", "postgres", dump], {port, fails: true});
    assert.equal(target("SELECT count(*) FROM pg_namespace WHERE nspname = 'eyrax_sync';"), "0");
    target("CREATE ROLE eyrax_sync_owner NOLOGIN; CREATE ROLE eyrax_sync_api NOLOGIN; CREATE ROLE eyrax_sync_device_admin NOLOGIN; CREATE ROLE eyrax_sync_shares NOLOGIN;");
    run("pg_restore.exe", ["--exit-on-error", "--single-transaction", "-d", "postgres", dump], {port});

    assert.equal(target(contents), expected);
    assert.equal(target(security), rules);
    for (const role of ["eyrax_sync_api", "eyrax_sync_device_admin", "eyrax_sync_shares"])
        assert.match(target(as(role, "SELECT * FROM eyrax_sync.operations;"), {fails: true}), /permission denied/);
    assert.equal(target(pull(3, 0)), "ok:1:a1\nok:2:a2");
    assert.equal(target(push(3, 11, 0, "a1")), "replayed:1");
    assert.equal(target(push(9, 14, 2, "ff")), "unauthorized");
    assert.equal(target(read(22)), "");
    console.log("PASS: datos, propietarios, permisos y restricciones idénticos; reintento y revocaciones anteriores conservados.");

    // Riesgo comprobado: un respaldo antiguo deshace lo posterior. Estas aserciones describen el límite, no lo aprueban.
    assert.equal(target(read(21)), "c1", "la copia revocada después del respaldo vuelve a entregarse");
    assert.equal(target(pull(3, 3)), "invalid", "el dispositivo adelantado detecta el retroceso mientras el servidor va por detrás");
    assert.equal(target(push(4, 15, 2, "b3")), "applied:3", "el dispositivo revocado después del respaldo vuelve a escribir");
    assert.equal(target(pull(3, 3)), "empty", "con la misma revisión y otro contenido, la divergencia queda oculta");
    console.log("LIMITE: un respaldo antiguo revive revocaciones posteriores y puede ocultar una divergencia.");

    // Cierre previo a reabrir la API, descrito en README.md.
    target(`UPDATE eyrax_sync.devices SET revoked_at = now() WHERE revoked_at IS NULL;
UPDATE eyrax_sync.shares SET revoked_at = now() WHERE revoked_at IS NULL;`);
    assert.equal(target(read(21)), "");
    for (const device of [3, 4]) assert.equal(target(pull(device, 0)), "unauthorized");
    assert.equal(target(as("eyrax_sync_device_admin", `SELECT eyrax_sync.register_device('${id(2)}','${id(5)}');`)), "t");
    assert.equal(target(pull(5, 0)), "ok:1:a1\nok:2:a2\nok:3:b3");
    console.log("PASS: el cierre corta dispositivos y copias; un alta nueva recupera el historial restaurado.");
} finally {
    for (const data of started) run("pg_ctl.exe", ["-D", data, "-m", "fast", "-w", "stop"]);
}
