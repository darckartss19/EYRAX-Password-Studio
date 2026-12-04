import {test} from 'node:test';
import assert from 'node:assert/strict';
import {sourceWindow, openReviewWindow} from './review_window.mjs';
import {capture, revalidate} from './context.mjs';

test('persistent view accepts only explicit bounded source identifiers',()=>{
  assert.equal(sourceWindow('chrome-extension://id/popup.html'),null);
  assert.deepEqual(sourceWindow('chrome-extension://id/popup.html?sourceTab=7&sourceWindow=2'),{tabId:7,windowId:2});
  for(const query of ['?sourceTab=7','?sourceTab=-1&sourceWindow=2','?sourceTab=7&sourceWindow=2&password=x',
    '?sourceTab=7&sourceTab=8&sourceWindow=2','?sourceTab=7&sourceWindow=4294967296','?sourceTab=7.0&sourceWindow=2']){
    assert.throws(()=>sourceWindow('chrome-extension://id/popup.html'+query));
  }
});
function api(){return {tabs:{query:async()=>[{id:7,windowId:2,url:'https://example.invalid/login'}],
  get:async()=>({id:7,windowId:2,url:'https://example.invalid/login'})},
  scripting:{executeScript:async()=>[{frameId:0,documentId:'doc-1',result:{origin:'https://example.invalid',top:true}}]},
  runtime:{getURL:path=>'chrome-extension://'+'a'.repeat(32)+'/'+path},
  windows:{create:async request=>{assert.deepEqual(Object.keys(request).sort(),['height','type','url','width']);
    assert.equal(request.type,'popup');assert.equal(request.url,'chrome-extension://'+'a'.repeat(32)+'/popup.html?sourceTab=7&sourceWindow=2');return {id:9}}}};}
test('launcher captures source first and never puts document metadata or pairing in URL',async()=>{
  await openReviewWindow(api());
  const denied=api();denied.tabs.query=async()=>[];
  denied.windows.create=async()=>assert.fail('must not open for invalid source');
  await assert.rejects(()=>openReviewWindow(denied));
});
test('persistent capture targets original window, detects selected tab and document changes',async()=>{
  const browser=api();
  browser.tabs.query=async query=>{assert.deepEqual(query,{active:true,windowId:2});return [{id:7,windowId:2,url:'https://example.invalid/login'}]};
  const context=await capture(browser,1000,{tabId:7,windowId:2});
  assert.equal(context.pinnedWindow,true);
  await revalidate(browser,context,1001);
  browser.tabs.get=async()=>({id:7,windowId:3,url:'https://example.invalid/login'});
  await assert.rejects(()=>revalidate(browser,context,1001));
  browser.tabs.get=api().tabs.get;
  browser.scripting.executeScript=async()=>[{frameId:0,documentId:'doc-2',result:{origin:'https://example.invalid',top:true}}];
  await assert.rejects(()=>revalidate(browser,context,1001));
  const other=api();other.tabs.query=async()=>[{id:8,windowId:2,url:'https://example.invalid/login'}];
  await assert.rejects(()=>capture(other,1000,{tabId:7,windowId:2}));
});
