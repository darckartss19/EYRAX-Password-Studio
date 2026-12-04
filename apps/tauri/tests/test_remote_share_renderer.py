"""Remote invitation UI with synthetic IPC; does not prove network or native dialogs."""
from pathlib import Path
import argparse
from playwright.sync_api import sync_playwright, expect

parser = argparse.ArgumentParser()
parser.add_argument('--screenshot', type=Path, required=True)
args = parser.parse_args()
mock = """
window.calls=[]; window.mode='success';
window.__TAURI__={core:{invoke:async(_, {request:r})=>{
  calls.push(structuredClone(r));
  if(r.action==='list'||r.action==='state')return {kind:'locked'};
  if(r.action==='read_remote_share'){
    if(mode==='late')await new Promise(resolve=>setTimeout(resolve,400));
    if(mode==='denied')throw Error('Invitación no disponible');
    return {kind:'shared',value:{title:'<img src=x>',username:'guest',url:'https://example.invalid',password:'synthetic-shared-password'}};
  }
  if(r.action==='revoke_remote_share'){if(!r.confirmed)throw Error('Confirmation missing');return {kind:'share_revoked'};}
  if(r.action==='publish_remote_share'){
    if(mode==='publish-late')await new Promise(resolve=>setTimeout(resolve,400));
    if(mode==='publish-error')throw Error('Resultado de red incierto');
    if(mode==='publish-cancel')return {kind:'cancelled'};
    if(!r.confirmed)throw Error('Confirmation missing');
    return {kind:'share_published'};
  }
  throw Error('Unexpected IPC action');
}}};
"""
with sync_playwright() as p:
    browser = p.chromium.launch(channel='msedge', headless=True)
    page = browser.new_page(viewport={'width':1120,'height':900})
    page.add_init_script(mock)
    page.goto((Path(__file__).resolve().parents[1]/'ui/index.html').as_uri())
    expect(page.locator('#status')).to_contain_text('bloqueada')
    def open_remote():
        page.locator('#read-share').click()
        page.locator('#remote-share-open').click()
        expect(page.locator('#remote-share-dialog')).to_be_visible()
    def fill(code='A'*64):
        for name,value in {'origin':'https://example.invalid','token':'synthetic-token','share_id':'01010101-0101-0101-0101-010101010101','code':code}.items():
            page.locator(f'#remote-share-form [name={name}]').fill(value)
    open_remote()
    expect(page.locator('#remote-share-revoke')).to_be_disabled()
    fill('invalid')
    page.locator('#remote-share-form .primary').click()
    expect(page.locator('#remote-share-dialog .form-error')).to_contain_text('64')
    assert not page.evaluate("calls.some(r=>r.action==='read_remote_share')")
    fill()
    args.screenshot.parent.mkdir(parents=True,exist_ok=True)
    page.screenshot(path=str(args.screenshot.with_stem(args.screenshot.stem+'-form')))
    page.locator('#remote-share-form .primary').click()
    expect(page.locator('#shared-view-dialog')).to_be_visible()
    expect(page.locator('#shared-title')).to_have_text('<img src=x>')
    assert page.locator('#shared-title img').count()==0
    expect(page.locator('#shared-password')).to_have_attribute('type','password')
    expect(page.locator('#shared-password')).to_have_value('synthetic-shared-password')
    expect(page.locator('#remote-share-form [name=token]')).to_have_value('')
    args.screenshot.parent.mkdir(parents=True,exist_ok=True)
    page.screenshot(path=str(args.screenshot))
    page.locator('[data-close=shared-view-dialog]').click()
    expect(page.locator('#shared-password')).to_have_value('')
    open_remote(); fill(''); page.locator('#remote-share-confirm').check()
    page.locator('#remote-share-revoke').click()
    expect(page.locator('#remote-share-dialog')).not_to_be_visible()
    expect(page.locator('#status')).to_contain_text('revocada')
    open_remote(); expect(page.locator('#remote-share-revoke')).to_be_disabled()
    fill(); page.evaluate("mode='denied'")
    page.locator('#remote-share-form .primary').click()
    expect(page.locator('#remote-share-dialog .form-error')).to_have_text('Invitación no disponible')
    expect(page.locator('#remote-share-form [name=token]')).to_have_value('')
    expect(page.locator('#remote-share-form [name=code]')).to_have_value('')
    fill(); page.evaluate("mode='late'")
    page.locator('#remote-share-form .primary').click()
    expect(page.locator('#remote-share-dialog')).to_have_attribute('aria-busy','true')
    page.keyboard.press('Escape')
    page.wait_for_timeout(550)
    expect(page.locator('#shared-view-dialog')).not_to_be_visible()
    expect(page.locator('#shared-password')).to_have_value('')
    open_remote(); page.locator('#publish-share-open').click()
    expect(page.locator('#publish-share-dialog')).to_be_visible()
    publication=page.locator('#publish-share-form')
    invite_id=publication.locator('[name=share_id]').input_value()
    assert len(invite_id)==36
    expiry=publication.locator('[name=expires_at]').input_value()
    for name,value in {'origin':'https://example.invalid','token':'synthetic-owner-token','vault_id':'01010101-0101-0101-0101-010101010101','recipient':'02020202-0202-0202-0202-020202020202','code':'B'*64}.items():
        publication.locator(f'[name={name}]').fill(value)
    publication.locator('.primary').click()
    assert not page.evaluate("calls.some(r=>r.action==='publish_remote_share')")
    page.locator('#publish-share-confirm').check()
    publication.locator('[name=expires_at]').fill('2000-01-01T00:00')
    publication.locator('.primary').click()
    expect(page.locator('#publish-share-dialog .form-error')).to_contain_text('7 días')
    publication.locator('[name=expires_at]').fill(expiry)
    page.screenshot(path=str(args.screenshot.with_stem(args.screenshot.stem+'-publication')))
    page.evaluate("mode='publish-cancel'")
    publication.locator('.primary').click()
    expect(publication.locator('[name=token]')).to_have_value('')
    expect(publication.locator('[name=code]')).to_have_value('')
    expect(publication.locator('[name=share_id]')).to_have_value(invite_id)
    for mode in ['publish-error','success']:
        publication.locator('[name=token]').fill('synthetic-owner-token')
        publication.locator('[name=code]').fill('B'*64)
        page.evaluate('(mode)=>window.mode=mode',mode)
        publication.locator('.primary').click()
        if mode=='publish-error':
            expect(page.locator('#publish-share-dialog .form-error')).to_have_text('Resultado de red incierto')
            expect(publication.locator('[name=share_id]')).to_have_value(invite_id)
            expect(publication.locator('[name=token]')).to_have_value('')
        else:
            expect(page.locator('#publish-share-dialog')).not_to_be_visible()
            expect(page.locator('#status')).to_contain_text('publicada')
    sent=page.evaluate("calls.filter(r=>r.action==='publish_remote_share')")
    assert len(sent)==3 and all(r['share_id']==invite_id and r['confirmed'] for r in sent)
    assert all('path' not in r for r in sent)
    open_remote(); page.locator('#publish-share-open').click()
    for name,value in {'origin':'https://example.invalid','token':'synthetic-owner-token','vault_id':'01010101-0101-0101-0101-010101010101','recipient':'02020202-0202-0202-0202-020202020202','code':'B'*64}.items():
        publication.locator(f'[name={name}]').fill(value)
    page.locator('#publish-share-confirm').check()
    page.evaluate("mode='publish-late'")
    publication.locator('.primary').click()
    expect(page.locator('#publish-share-dialog')).to_have_attribute('aria-busy','true')
    page.keyboard.press('Escape')
    page.locator('#status').evaluate("node=>node.textContent='Publicación cerrada'")
    page.wait_for_timeout(550)
    expect(page.locator('#publish-share-dialog')).not_to_be_visible()
    expect(page.locator('#status')).to_have_text('Publicación cerrada')
    expect(publication.locator('[name=token]')).to_have_value('')
    browser.close()
print('PASS: read-only view, literal metadata, hidden password, validation, revocation confirmation, late read, publication confirmation/expiry/cancel/error/success, stable invitation ID and field cleanup; IPC simulated.')
