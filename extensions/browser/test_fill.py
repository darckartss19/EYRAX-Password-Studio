"""Synthetic HTTPS DOM in Edge (or EYRAX_BROWSER_CHANNEL); no extension, host, vault or external requests."""
import os
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parent
fixture = '<!doctype html><form action="/login" method="post"><input autocomplete="username"><input type="password" autocomplete="current-password"><button>Entrar</button></form>'
with sync_playwright() as p:
    browser = p.chromium.launch(channel=os.environ.get('EYRAX_BROWSER_CHANNEL', 'msedge'), headless=True)
    print('Navegador:', browser.browser_type.name, os.environ.get('EYRAX_BROWSER_CHANNEL', 'msedge'), browser.version)
    page = browser.new_page()
    def route(request):
        name = request.request.url.rsplit('/', 1)[-1]
        if name == 'forms.mjs':
            if not (root / name).is_file():
                request.fulfill(status=404, body='missing module')
            else:
                request.fulfill(path=str(root / name), content_type='text/javascript')
        else:
            request.fulfill(body=fixture, content_type='text/html')
    page.route('https://example.invalid/**', route)
    page.goto('https://example.invalid/test')
    page.evaluate("""async()=>{
      window.api=await import('/forms.mjs');
      window.credential={username:'synthetic-user',password:'fictitious-password'};
      window.expected='https://example.invalid';
      window.inspect=()=>api.inspectForm(expected);
      window.write=target=>api.writeApprovedForm(expected,Date.now()+30000,target,credential);
      window.submissions=0;
      document.addEventListener('submit',e=>{submissions++;e.preventDefault()});
    }""")
    target = page.evaluate('inspect()')
    assert target['action'] == 'https://example.invalid/login'
    assert page.evaluate('(t)=>write(t)', target) is True
    assert page.locator('input[autocomplete=username]').input_value() == 'synthetic-user'
    assert page.locator('input[type=password]').input_value() == 'fictitious-password'
    assert page.evaluate('submissions') == 0
    assert page.evaluate('(t)=>write(t)', target) is False  # Do not overwrite values.

    cases = [
        "document.forms[0].action='https://other.invalid/login'",
        "document.forms[0].method='get'",
        "document.querySelector('[type=password]').autocomplete='new-password'",
        "document.querySelector('[type=password]').hidden=true",
        "document.querySelector('[type=password]').disabled=true",
        "document.querySelector('[type=password]').readOnly=true",
        "document.querySelector('[type=password]').style.opacity='0'",
        "document.querySelector('[type=password]').style.transform='scale(0)'",
        "document.querySelector('[type=password]').style.position='fixed';document.querySelector('[type=password]').style.left='-9999px'",
        "document.body.insertAdjacentHTML('beforeend','<div style=\"position:fixed;inset:0;background:white;z-index:999\"></div>')",
        "document.querySelector('[type=password]').value='already-entered'",
        "document.querySelector('[autocomplete=username]').remove()",
        "document.forms[0].append(document.querySelector('[type=password]').cloneNode())",
        "document.body.append(document.forms[0].cloneNode(true))",
        "document.querySelector('[type=password]').setAttribute('formaction','https://other.invalid')",
        "document.forms[0].insertAdjacentHTML('beforeend','<input type=image formaction=\"https://other.invalid/capture\">')",
        "document.forms[0].id='login';document.body.insertAdjacentHTML('beforeend','<input form=login type=image formaction=\"https://other.invalid/capture\">')",
        "document.forms[0].id='login';document.body.insertAdjacentHTML('beforeend','<input form=login type=image formmethod=get>')",
    ]
    for mutation in cases:
        page.evaluate('(html)=>{document.body.innerHTML=html}', fixture)
        target = page.evaluate('inspect()')
        assert target is not None
        page.evaluate(mutation)
        assert page.evaluate('(t)=>write(t)', target) is False, mutation
        assert page.locator('[autocomplete=username]').count() == 0 or page.locator('[autocomplete=username]').first.input_value() == ''
    for name in ['getAttribute', 'elements']:
        page.evaluate('(html)=>{document.body.innerHTML=html}', fixture)
        page.evaluate('(name)=>document.forms[0].insertAdjacentHTML("afterbegin",`<input type=hidden name="${name}">`)', name)
        target = page.evaluate('inspect()')
        assert target is not None
        assert page.evaluate('(t)=>write(t)', target) is True
        assert page.locator('input[type=password]').input_value() == 'fictitious-password'
    page.evaluate('(html)=>{document.body.innerHTML=html}', fixture)
    target = page.evaluate('inspect()')
    assert page.evaluate('(t)=>api.writeApprovedForm(expected,Date.now()-1,t,credential)', target) is False
    assert page.evaluate("()=>api.inspectForm('https://other.invalid')") is None
    browser.close()
print('PASS: real browser DOM, explicit login fields, no submit, hostile form mutations and expiry; no native/browser-extension integration')
