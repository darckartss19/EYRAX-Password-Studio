// Test-only runtime adapter: real native process + mTLS, no browser registration.
import { execFile } from 'node:child_process';
import { endianness } from 'node:os';
import assert from 'node:assert/strict';
import { pairedDiagnosticStatus, prepareFillRequest, cancelFillRequest, fetchFillRequest } from './native.mjs';

const [executable, id, mode] = process.argv.slice(2);
assert(executable && /^[a-p]{32}$/.test(id));
assert(!mode || mode==='collect');
const chunks = [];
let total = 0;
for await (const chunk of process.stdin) {
  total += chunk.length;
  assert(total <= 16384);
  chunks.push(chunk);
}
const input = Buffer.concat(chunks).toString('utf8');
const config = mode==='collect' ? JSON.parse(input) : null;
const pairing = config ? config.pairing : input;
const little = endianness() === 'LE';
const runtime = {
  sendNativeMessage(host, request, callback) {
    assert.equal(host, 'studio.eyrax.diagnostic');
    const body = Buffer.from(JSON.stringify(request));
    const header = Buffer.alloc(4);
    if (little) header.writeUInt32LE(body.length); else header.writeUInt32BE(body.length);
    const child = execFile(executable, [`chrome-extension://${id}/`],
      { encoding: 'buffer', timeout: 10000, maxBuffer: 16388 }, (error, stdout, stderr) => {
        if (error || stderr.length || stdout.length < 4) {
          runtime.lastError = { message: 'Native process rejected diagnostic' };
          callback();
          delete runtime.lastError;
          return;
        }
        const length = little ? stdout.readUInt32LE() : stdout.readUInt32BE();
        assert(length > 0 && length <= 16384 && stdout.length === length + 4);
        callback(JSON.parse(stdout.subarray(4).toString('utf8')));
      });
    child.stdin.end(Buffer.concat([header, body]));
  },
};
if(mode==='collect') {
  const status=await pairedDiagnosticStatus(runtime,pairing);
  assert.equal(status.state,'paired_bridge');assert.equal(status.vault_connected,true);
  const credential=await fetchFillRequest(runtime,pairing,config.ticket,config.page);
  try {assert.equal(credential.state,'credential');assert.equal(credential.username,'synthetic-user');assert.equal(credential.password,'fictitious-password');}
  finally {credential.username='';credential.password='';}
  console.log('PASS: extension JS collection -> real native process -> approved Session over mTLS; runtime API ADAPTED');
} else {
const result = await pairedDiagnosticStatus(runtime, pairing);
assert.deepEqual(result, { version: 1, state: 'paired_diagnostic', vault_connected: false });
const pending = await prepareFillRequest(runtime, pairing, {tabId:7,windowId:2,frameId:0,
  documentId:'doc-js-adapter',origin:'https://example.invalid',form:{formIndex:0,usernameIndex:0,
    passwordIndex:1,action:'https://example.invalid/login',method:'post'}});
assert.equal(pending.state, 'pending_owner');
const cancelled = await cancelFillRequest(runtime, pairing, pending.request_id);
assert.equal(cancelled.cancelled, true);
console.log('PASS: extension JS status/prepare/cancel -> real native process -> Session worker over mTLS; runtime API ADAPTED');
}
