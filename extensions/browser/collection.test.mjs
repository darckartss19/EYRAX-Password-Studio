import {test} from 'node:test';
import assert from 'node:assert/strict';
import {collectAndFill} from './collection.mjs';

function fixture(mode='credential') {
  const target={formIndex:0,usernameIndex:0,passwordIndex:1,action:'https://example.invalid/login',method:'post'};
  const context={tabId:7,windowId:2,frameId:0,documentId:'doc-1',origin:'https://example.invalid',expiresAt:Date.now()+30000,pinnedWindow:true};
  const state={documentId:'doc-1',action:target.action,focused:false,active:true,nativeCalls:0,writes:0,focusCalls:0};
  const api={tabs:{query:async()=>[{id:7,windowId:2}],get:async()=>({windowId:2,url:context.origin})},
    windows:{get:async()=>({id:2,focused:state.focused}),update:async(id,options)=>{assert.equal(id,2);assert.deepEqual(options,{focused:true});state.focusCalls++;state.focused=true;if(state.afterFocus)state.afterFocus();}},
    scripting:{executeScript:async request=>{
      assert.deepEqual(request.target,{tabId:7,documentIds:['doc-1']});assert.equal(request.world,'ISOLATED');
      let result;
      if(!request.args)result={origin:context.origin,top:true};
      else if(request.args.length===1)result={...target,action:state.action};
      else {assert.equal(request.args.length,4);state.writes++;state.retained=request.args[3];state.snapshot={...request.args[3]};if(state.rejectWrite)throw Error('write unconfirmed');result=true;}
      return [{frameId:0,documentId:state.documentId,result}];
    }},runtime:{sendNativeMessage(_host,request,callback){
      state.nativeCalls++;assert.equal(request.action,'fetch_fill');assert.equal(request.request_id,'a'.repeat(32));
      assert.equal('confirmed' in request,false);
      state.wire=mode==='credential'?{version:1,state:'credential',request_id:request.request_id,username:'synthetic-user',password:'fictitious-password'}:
        {version:1,state:'pending_owner',request_id:request.request_id};
      if(state.afterNative)state.afterNative();callback(state.wire);
    }}};
  return {api,state,pending:{id:'a'.repeat(32),context,target}};
}

test('approved collection rechecks, focuses original window, fills once and clears credential references',async()=>{
  const {api,state,pending}=fixture();
  assert.equal(await collectAndFill(api,'fictitious',pending,()=>state.active),true);
  assert.equal(state.nativeCalls,1);assert.equal(state.focusCalls,1);assert.equal(state.writes,1);
  assert.equal(state.snapshot.password,'fictitious-password');
  assert.deepEqual(Object.keys(state.snapshot).sort(),['password','username']);
  assert.equal(state.retained.password,'');assert.equal(state.wire.password,'');
});
test('pending approval never focuses or writes; expired context never collects',async()=>{
  const {api,state,pending}=fixture('pending');
  assert.equal(await collectAndFill(api,'fictitious',pending,()=>true),false);
  assert.equal(state.writes,0);assert.equal(state.focusCalls,0);
  pending.context.expiresAt=Date.now()-1;
  await assert.rejects(()=>collectAndFill(api,'fictitious',pending,()=>true));
  assert.equal(state.nativeCalls,1);
});
test('document, form or closed review after collection discard credentials before injection',async()=>{
  for(const mutation of [s=>s.documentId='doc-2',s=>s.action='https://example.invalid/changed',s=>s.active=false]){
    const {api,state,pending}=fixture();state.afterNative=()=>mutation(state);
    await assert.rejects(()=>collectAndFill(api,'fictitious',pending,()=>state.active));
    assert.equal(state.writes,0);assert.equal(state.wire.password,'');
  }
});
test('navigation during focus and uncertain DOM write still clear credential',async()=>{
  const changed=fixture();changed.state.afterFocus=()=>changed.state.documentId='doc-2';
  await assert.rejects(()=>collectAndFill(changed.api,'fictitious',changed.pending,()=>true));
  assert.equal(changed.state.writes,0);assert.equal(changed.state.wire.password,'');
  const failed=fixture();failed.state.rejectWrite=true;
  await assert.rejects(()=>collectAndFill(failed.api,'fictitious',failed.pending,()=>true));
  assert.equal(failed.state.retained.password,'');
});
