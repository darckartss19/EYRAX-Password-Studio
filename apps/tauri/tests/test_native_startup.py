"""Native WebView2 smoke test. No mocks, no real credentials or native dialogs."""
import argparse
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

parser=argparse.ArgumentParser()
parser.add_argument("--cdp",required=True)
parser.add_argument("--screenshot",type=Path,required=True)
args=parser.parse_args()
with sync_playwright() as playwright:
    browser=playwright.chromium.connect_over_cdp(args.cdp)
    pages=[page for context in browser.contexts for page in context.pages]
    pages=[page for page in pages if "localhost" in page.url]
    assert len(pages)==1, [page.url for page in pages]
    page=pages[0]
    expect(page.locator("h1")).to_have_text("Tu bóveda local")
    expect(page.locator("#locked")).to_be_visible()
    expect(page.locator("#workspace")).not_to_be_visible()
    assert page.evaluate("typeof window.__TAURI__.core.invoke") == "function"
    result=page.evaluate("""async()=>{
      const invoke=window.__TAURI__.core.invoke;
      const results={};
      for(const [name,command,args] of [
        ['locked','dispatch',{request:{action:'list'}}],
        ['invalid','dispatch',{request:{action:'unrecognized'}}],
        ['extra','dispatch',{request:{action:'list',unexpected:true}}],
        ['shell','plugin:shell|execute',{program:'does-not-exist'}],
        ['remote_read','dispatch',{request:{action:'read_remote_share',origin:'https://example.invalid',token:'synthetic-token',share_id:'01010101-0101-0101-0101-010101010101',code:'invalid'}}],
        ['remote_revoke','dispatch',{request:{action:'revoke_remote_share',origin:'https://example.invalid',token:'synthetic-token',share_id:'01010101-0101-0101-0101-010101010101',confirmed:false}}],
        ['remote_publish','dispatch',{request:{action:'publish_remote_share',origin:'https://example.invalid',token:'synthetic-token',share_id:'01010101-0101-0101-0101-010101010101',vault_id:'01010101-0101-0101-0101-010101010101',recipient:'02020202-0202-0202-0202-020202020202',expires_at:'invalid',code:'A'.repeat(64),confirmed:false}}]
      ]){
        try{await invoke(command,args);results[name]='unexpected success';}
        catch(error){results[name]=String(error);}
      }
      results.lock=await invoke('dispatch',{request:{action:'lock',discard:false}});
      return results;
    }""")
    assert "bloqueada" in result["locked"], result
    for name in ["invalid","extra","shell","remote_read","remote_revoke","remote_publish"]:
        assert result[name] != "unexpected success", result
    assert result["lock"]["kind"]=="locked", result
    assert page.evaluate("localStorage.length")==0
    page.locator('#read-share').click()
    page.locator('#remote-share-open').click()
    expect(page.locator('#remote-share-dialog')).to_be_visible()
    page.locator('#publish-share-open').click()
    expect(page.locator('#publish-share-dialog')).to_be_visible()
    expect(page.locator('#publish-share-form [name=token]')).to_have_attribute('type','password')
    expect(page.locator('#publish-share-confirm')).not_to_be_checked()
    args.screenshot.parent.mkdir(parents=True,exist_ok=True)
    page.screenshot(path=str(args.screenshot),full_page=True)
    page.keyboard.press('Escape')
    browser.close()
print("PASS: native WebView2, actual IPC, locked boundary, strict requests, shell denied, no browser storage, remote sharing validation and publication form; no network or native file selector exercised")
