"""Real installed extension/native messaging/scripting. DevTools invokes action on a synthetic HTTPS tab."""
import argparse
import json
from pathlib import Path
import queue
import sys
import threading
import uuid
from playwright.sync_api import sync_playwright, expect
from test_opera_native import validate_host, temporary_registration, require_absent

def wait_for_owner():
    result = queue.Queue()
    threading.Thread(target=lambda: result.put(sys.stdin.buffer.readline(64)), daemon=True).start()
    if result.get(timeout=10) != b'APPROVED\n':
        raise RuntimeError('Owner fixture did not authorize this request.')

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--opera', type=Path, required=True)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--extension-id', required=True)
    parser.add_argument('--expected-sha256', required=True)
    parser.add_argument('--work-dir', type=Path, required=True)
    args = parser.parse_args()
    manifest = validate_host(args.manifest, args.extension_id, args.expected_sha256)
    require_absent()
    raw = sys.stdin.buffer.readline(16385)
    if len(raw) > 16384 or not raw.endswith(b'\n'):
        raise RuntimeError('Bounded fixture config required on private stdin.')
    config = json.loads(raw)
    if set(config) != {'pairing'} or not isinstance(config['pairing'], str):
        raise RuntimeError('Unexpected fixture config.')
    profile = args.work_dir.resolve(strict=True) / ('opera-fill-' + str(uuid.uuid4()))
    profile.mkdir()
    extension = Path(__file__).resolve().parent
    fixture = '<!doctype html><title>EYRAX synthetic login</title><form action="/login" method="post"><input type="hidden" name="getAttribute"><input type="hidden" name="elements"><input autocomplete="username"><input type="password" autocomplete="current-password"><button>Entrar</button></form>'
    posts, unexpected, logs = [], [], []
    with sync_playwright() as p:
        context = p.chromium.launch_persistent_context(str(profile), executable_path=str(args.opera),
            headless=True, timeout=15000, ignore_default_args=['--disable-extensions'],
            args=['--disable-extensions-except='+str(extension), '--load-extension='+str(extension),
                  '--no-first-run', '--no-default-browser-check', '--enable-automation',
                  '--host-resolver-rules=MAP * ~NOTFOUND'])
        context.set_default_timeout(6000)
        def intercept(route):
            request = route.request
            if request.url.startswith(('https://example.invalid/', 'https://other.invalid/')):
                if request.method != 'GET':
                    posts.append(request.method)
                    route.abort()
                else:
                    route.fulfill(body=fixture, content_type='text/html')
            else:
                unexpected.append(request.url)
                route.abort()
        context.route('http://**/*', intercept)
        context.route('https://**/*', intercept)
        try:
            browser = context.browser.new_browser_cdp_session()
            arguments = browser.send('Browser.getBrowserCommandLine')['arguments']
            profiles = [Path(arg.split('=',1)[1].strip('"')).resolve() for arg in arguments if arg.startswith('--user-data-dir=')]
            assert profiles == [profile.resolve()]
            control = context.new_page()
            control.goto(f'chrome-extension://{args.extension_id}/popup.html')
            control.on('console', lambda item: logs.append(item.text))
            expect(control.locator('#extension-id')).to_have_text(args.extension_id)
            site = context.new_page()
            site.goto('https://example.invalid/login')
            site.evaluate("window.submissions=0;document.addEventListener('submit',event=>{submissions++;event.preventDefault()})")
            site.bring_to_front()
            before = control.evaluate("async()=>{try{await (await import('./context.mjs')).capture(chrome);return true}catch{return false}}")
            assert before is False
            targets = browser.send('Target.getTargets', {'filter':[{'exclude':False}]})['targetInfos']
            tabs = [item for item in targets if item['type']=='tab' and item['url']==site.url]
            assert len(tabs)==1
            browser.send('Extensions.triggerAction', {'id':args.extension_id,'targetId':tabs[0]['targetId']})
            captured = control.evaluate("async()=>await (await import('./context.mjs')).capture(chrome)")
            assert captured['origin']=='https://example.invalid' and captured['documentId']
            previous = set(context.pages)
            with context.expect_page() as opened:
                control.evaluate("async()=>await (await import('./review_window.mjs')).openReviewWindow(chrome)")
            review = opened.value
            assert review not in previous
            review.wait_for_url(f'chrome-extension://{args.extension_id}/popup.html?*')
            review.on('console', lambda item: logs.append(item.text))
            expect(review.locator('#review-window-status')).to_contain_text('Ventana persistente')
            review.locator('#review').click()
            expect(review.locator('#origin')).to_have_text('https://example.invalid')
            review.locator('#inspect-form').click()
            expect(review.locator('#form-destination')).to_have_text('POST · https://example.invalid/login')
            with temporary_registration(manifest, profile/'native-host-test-receipt.json'):
                review.locator('#pairing-input').fill(config['pairing'])
                review.locator('#request-submit').click()
                expect(review.locator('#pairing-status')).to_contain_text('Solicitud enviada')
                expect(review.locator('#pairing-input')).to_have_value('')
                print('READY_FOR_APPROVAL', flush=True)
                wait_for_owner()
                review.locator('#pairing-input').fill(config['pairing'])
                review.locator('#request-collect').click()
                expect(review.locator('#pairing-status')).to_contain_text('Campos rellenados', timeout=10000)
                expect(site.locator('[autocomplete=username]')).to_have_value('synthetic-user')
                expect(site.locator('[type=password]')).to_have_value('fictitious-password')
                expect(review.locator('#request-collect')).to_be_disabled()
                expect(review.locator('#pairing-input')).to_have_value('')
                assert site.evaluate('submissions')==0 and not posts
                assert 'fictitious-password' not in review.locator('body').inner_text()
                assert not any('fictitious-password' in item for item in logs)
                assert not (unexpected and any('fictitious' in item for item in unexpected))
                review.screenshot(path=str(profile/'opera-fill-review.png'), full_page=True)
                site.goto('https://example.invalid/after-reload')
                site.bring_to_front()
                assert control.evaluate('(old)=>Date.now()<old.expiresAt', captured)
                fresh = control.evaluate("async()=>await (await import('./context.mjs')).capture(chrome)")
                assert fresh['documentId'] != captured['documentId']
                rejected = control.evaluate("async(old)=>{try{await (await import('./context.mjs')).revalidate(chrome,old);return false}catch{return true}}", captured)
                assert rejected
                site.goto('https://other.invalid/login')
                revoked = control.evaluate("async()=>{try{await (await import('./context.mjs')).capture(chrome);return false}catch{return true}}")
                assert revoked
                expect(site.locator('[type=password]')).to_have_value('')
            result = {'result':'PASS','extensionId':args.extension_id,'browserAPIs':'REAL',
                'actionInvocation':'DevTools Extensions.triggerAction','documentId':captured['documentId'],
                'submits':0,'registration':'removed','profile':str(profile),'oldDocumentRejected':True,
                'crossOriginPermissionRevoked':True,'namedFormControls':'getAttribute,elements'}
            (profile/'result.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
            print(json.dumps(result), flush=True)
        finally:
            context.close()

if __name__=='__main__':
    try:
        main()
    except Exception as error:
        # Playwright exception text can contain a fill value; never log pairing.
        print('FAIL: installed fill test: '+type(error).__name__, file=sys.stderr)
        raise SystemExit(1)
