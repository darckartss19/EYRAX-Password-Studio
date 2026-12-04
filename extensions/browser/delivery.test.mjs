import { test } from 'node:test';
import assert from 'node:assert/strict';
import { inspectLogin, fillLogin } from './delivery.mjs';

const target = { formIndex: 0, usernameIndex: 0, passwordIndex: 1, method: 'post', action: 'https://example.invalid/login' };
test('persistent review cannot inject a credential into an unfocused source window',async()=>{
  for(const focused of [false,true]){
    const {api,context,calls}=fixture();context.pinnedWindow=true;
    api.windows={get:async id=>{assert.equal(id,2);return {id:2,focused}}};
    const credential={username:'synthetic-user',password:'fictitious-password'};
    if(focused)assert.equal(await fillLogin(api,context,target,credential),true);
    else {await assert.rejects(()=>fillLogin(api,context,target,credential));assert.equal(calls.some(call=>call.args?.length===4),false);}
    assert.equal(credential.password,'');
  }
});
function fixture() {
  const context = { tabId: 7, windowId: 2, frameId: 0, documentId: 'doc-1', origin: 'https://example.invalid', expiresAt: Date.now()+30000 };
  const calls = [];
  const api = { tabs: { query: async()=>[{id:7,windowId:2}], get: async()=>({url:context.origin,windowId:2}) },
    scripting: { executeScript: async request => {
      calls.push(request);
      assert.deepEqual(request.target, { tabId:7, documentIds:['doc-1'] });
      assert.equal(request.world,'ISOLATED');
      return [{frameId:0,documentId:'doc-1',result:request.args?(request.args.length===1?target:true):{origin:context.origin,top:true}}];
    } } };
  return {api,context,calls};
}

test('inspection and delivery use exact document and return no credentials', async()=>{
  const {api,context,calls}=fixture();
  assert.deepEqual(await inspectLogin(api,context),target);
  const credential={username:'synthetic-user',password:'fictitious-password'};
  assert.equal(await fillLogin(api,context,target,credential),true);
  assert.deepEqual(credential,{username:'',password:''});
  assert.equal(calls.length,4);
});

test('navigation prevents secret injection and clears supplied credential', async()=>{
  const {api,context,calls}=fixture();
  api.tabs.get=async()=>({url:'https://other.invalid',windowId:2});
  const credential={username:'synthetic-user',password:'fictitious-password'};
  await assert.rejects(()=>fillLogin(api,context,target,credential));
  assert.equal(calls.length,0);
  assert.deepEqual(credential,{username:'',password:''});
});

test('ambiguous inspection and rejected delivery are errors without payload reflection',async()=>{
  const {api,context}=fixture();
  let count=0;
  api.scripting.executeScript=async()=>[{frameId:0,documentId:'doc-1',result:++count%2?{origin:context.origin,top:true}:null}];
  await assert.rejects(()=>inspectLogin(api,context));
  const credential={username:'synthetic-user',password:'fictitious-password'};
  await assert.rejects(()=>fillLogin(api,context,target,credential));
  assert.equal(credential.password,'');
});
