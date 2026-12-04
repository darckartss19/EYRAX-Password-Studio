import { test } from 'node:test';
import assert from 'node:assert/strict';
import { diagnosticStatus, pairedDiagnosticStatus, prepareFillRequest, cancelFillRequest, fetchFillRequest } from './native.mjs';

const page={tabId:7,windowId:2,frameId:0,documentId:'doc-1',origin:'https://example.invalid',
  form:{formIndex:0,usernameIndex:0,passwordIndex:1,action:'https://example.invalid/login',method:'post'}};
const ticket='a'.repeat(32);
test('fetch accepts only correlated credential or pending, clears wire and request references',async()=>{
  let request,wire;
  const runtime={sendNativeMessage(_host,r,cb){request=r;wire={version:1,state:'credential',request_id:ticket,username:'synthetic-user',password:'fictitious-password'};cb(wire)}};
  const result=await fetchFillRequest(runtime,'fictitious',ticket,page);
  assert.equal(request.action,'fetch_fill');assert.equal(request.pairing,'');
  assert.equal(result.password,'fictitious-password');assert.equal(wire.password,'');assert.equal(wire.username,'');
  result.password='';result.username='';
  const pending=await fetchFillRequest({sendNativeMessage(_h,_r,cb){cb({version:1,state:'pending_owner',request_id:ticket})}},'fictitious',ticket,page);
  assert.deepEqual(pending,{version:1,state:'pending_owner',request_id:ticket});
});
test('fetch rejects unexpected fields, wrong ticket and invalid credential without retaining wire secrets',async()=>{
  const good={version:1,state:'credential',request_id:ticket,username:'synthetic-user',password:'fictitious-password'};
  for(const override of [{request_id:'b'.repeat(32)},{master:'fictitious'},{version:2},{password:''},
    {password:'界'.repeat(400)},{username:'bad\nuser'},{state:'approved'},{state:'pending_owner'}]){
    const wire={...good,...override};
    await assert.rejects(()=>fetchFillRequest({sendNativeMessage(_h,_r,cb){cb(wire)}},'fictitious',ticket,page));
    assert.equal(wire.username,'');assert.equal(wire.password,'');
  }
});
test('fetch timeout wipes a late credential and runtime errors wipe received credentials',async()=>{
  let callback,request;
  await assert.rejects(()=>fetchFillRequest({sendNativeMessage(_h,r,cb){request=r;callback=cb}},'fictitious',ticket,page,5));
  assert.equal(request.pairing,'');
  const late={version:1,state:'credential',request_id:ticket,username:'synthetic-user',password:'fictitious-password'};
  callback(late);assert.equal(late.password,'');assert.equal(late.username,'');
  const wire={...late,username:'synthetic-user',password:'fictitious-password'};
  await assert.rejects(()=>fetchFillRequest({lastError:{message:'closed'},sendNativeMessage(_h,_r,cb){cb(wire)}},'fictitious',ticket,page));
  assert.equal(wire.password,'');
  await assert.rejects(()=>fetchFillRequest({sendNativeMessage(_h,r){request=r;throw Error('closed')}},'fictitious',ticket,page));
  assert.equal(request.pairing,'');
});
test('metadata requests send only context and clear pairing after completion',async()=>{
  let retained;
  const runtime={sendNativeMessage(host,request,cb){
    assert.equal(host,'studio.eyrax.diagnostic');retained=request;
    if(request.action==='prepare_fill'){
      assert.deepEqual(request,{action:'prepare_fill',version:1,pairing:'fictitious',page});
      cb({version:1,state:'pending_owner',request_id:ticket});
    }else{assert.equal(request.request_id,ticket);cb({version:1,state:'cancelled',cancelled:true});}
  }};
  assert.equal((await prepareFillRequest(runtime,'fictitious',page)).request_id,ticket);
  assert.equal(retained.pairing,'');
  assert.equal((await cancelFillRequest(runtime,'fictitious',ticket)).cancelled,true);
  assert.equal(retained.pairing,'');
});
test('metadata protocol rejects injected fields and invalid replies',async()=>{
  let calls=0;
  const never={sendNativeMessage(){calls++}};
  for(const altered of [{...page,confirmed:true},{...page,frameId:1},{...page,origin:'http://example.invalid'},
    {...page,form:{...page.form,action:'https://other.invalid/login'}},{...page,entryId:1}]){
    await assert.rejects(()=>prepareFillRequest(never,'fictitious',altered));
  }
  await assert.rejects(()=>cancelFillRequest(never,'fictitious','invalid'));
  await assert.rejects(()=>prepareFillRequest(never,'界'.repeat(6000),page));
  assert.equal(calls,0);
  for(const reply of [null,{version:1,state:'pending_owner',request_id:'bad'},
    {version:1,state:'approved',request_id:ticket},{version:1,state:'pending_owner',request_id:ticket,password:'fictitious'}]){
    await assert.rejects(()=>prepareFillRequest({sendNativeMessage(_h,_r,cb){cb(reply)}},'fictitious',page));
  }
  await assert.rejects(()=>cancelFillRequest({sendNativeMessage(_h,_r,cb){cb({version:1,state:'cancelled',cancelled:'true'})}},'fictitious',ticket));
});
test('metadata timeout and synchronous failure clear pairing',async()=>{
  let retained,callback;
  await assert.rejects(()=>prepareFillRequest({sendNativeMessage(_h,r,cb){retained=r;callback=cb}},'fictitious',page,5));
  assert.equal(retained.pairing,'');callback({version:1,state:'pending_owner',request_id:ticket});
  await assert.rejects(()=>cancelFillRequest({sendNativeMessage(_h,r){retained=r;throw Error('absent')}},'fictitious',ticket));
  assert.equal(retained.pairing,'');
});

const good = { version: 1, state: 'diagnostic_only', vault_connected: false };
test('shared bridge status requires the exact state and vault flag pair',async()=>{
  const reply={version:1,state:'paired_bridge',vault_connected:true};
  assert.deepEqual(await pairedDiagnosticStatus({sendNativeMessage(_h,_r,cb){cb(reply)}},'fictitious'),reply);
  for(const wrong of [{...reply,vault_connected:false},{...reply,state:'paired_diagnostic'},{...reply,password:'fictitious'}]){
    await assert.rejects(()=>pairedDiagnosticStatus({sendNativeMessage(_h,_r,cb){cb(wrong)}},'fictitious'));
  }
});

test('paired diagnostic sends bounded package and discards request reference', async()=>{
  const paired={...good,state:'paired_diagnostic'};
  let retained;
  const runtime={sendNativeMessage(host,message,callback){
    assert.equal(host,'studio.eyrax.diagnostic');
    assert.deepEqual(message,{action:'bridge_status',version:1,pairing:'fictitious-package'});
    retained=message;callback(paired);
  }};
  assert.deepEqual(await pairedDiagnosticStatus(runtime,'fictitious-package'),paired);
  assert.equal(retained.pairing,'');
});

test('paired diagnostic rejects wrong reply, empty input and oversized serialized frame',async()=>{
  const runtime={sendNativeMessage(_h,_m,cb){cb(good)}};
  await assert.rejects(()=>pairedDiagnosticStatus(runtime,'fictitious-package'));
  let calls=0;
  const never={sendNativeMessage(){calls++}};
  for(const packageText of ['',null,'x'.repeat(16384),'界'.repeat(6000)]){
    await assert.rejects(()=>pairedDiagnosticStatus(never,packageText));
  }
  assert.equal(calls,0);
});
test('diagnostic sends only status to fixed host and validates response', async () => {
  const runtime = { sendNativeMessage(host, message, callback) {
    assert.equal(host, 'studio.eyrax.diagnostic');
    assert.deepEqual(message, { action: 'status', version: 1 });
    callback(good);
  } };
  assert.deepEqual(await diagnosticStatus(runtime), good);
});

test('missing host, runtime errors and malformed replies fail closed', async () => {
  for (const reply of [null, {}, { ...good, version: 2 }, { ...good, vault_connected: true },
    { ...good, state: 'unlocked' }, { ...good, password: 'ficticia' }]) {
    await assert.rejects(() => diagnosticStatus({ sendNativeMessage(_h, _m, cb) { cb(reply); } }));
  }
  await assert.rejects(() => diagnosticStatus({ lastError: { message: 'host absent' }, sendNativeMessage(_h, _m, cb) { cb(); } }));
  await assert.rejects(() => diagnosticStatus({ sendNativeMessage() { throw Error('blocked'); } }));
});

test('timeout rejects and a late callback cannot change result', async () => {
  let callback;
  await assert.rejects(() => diagnosticStatus({ sendNativeMessage(_h, _m, cb) { callback = cb; } }, 5));
  callback(good);
});

test('paired timeout clears request even if native callback arrives later',async()=>{
  let retained, callback;
  await assert.rejects(()=>pairedDiagnosticStatus({sendNativeMessage(_h,message,cb){retained=message;callback=cb}},'fictitious-package',5));
  assert.equal(retained.pairing,'');
  callback({...good,state:'paired_diagnostic'});
});
