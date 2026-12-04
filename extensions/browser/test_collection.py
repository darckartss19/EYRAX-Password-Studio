"""Real synthetic HTTPS DOM. Browser APIs adapted; optional real host/Session via stdin config."""
import argparse
import json
import re
import struct
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlparse
from playwright.sync_api import sync_playwright

parser = argparse.ArgumentParser()
parser.add_argument('--host')
parser.add_argument('--id')
args = parser.parse_args()
config = None
if args.host:
    assert re.fullmatch('[a-p]{32}', args.id or '')
    payload = sys.stdin.buffer.read(16385)
    assert len(payload) <= 16384
    config = json.loads(payload)

def native_exchange(request):
    if not args.host:
        return {'version': 1, 'state': 'credential', 'request_id': request['request_id'],
                'username': 'synthetic-user', 'password': 'fictitious-password'}
    body = json.dumps(request, ensure_ascii=False).encode('utf-8')
    assert 0 < len(body) <= 16384
    result = subprocess.run([args.host, f'chrome-extension://{args.id}/'],
                            input=struct.pack('=I', len(body)) + body, capture_output=True, timeout=12)
    assert result.returncode == 0 and not result.stderr
    assert 4 < len(result.stdout) <= 16388
    length = struct.unpack('=I', result.stdout[:4])[0]
    assert len(result.stdout) == length + 4
    return json.loads(result.stdout[4:])

root = Path(__file__).resolve().parent
modules = {'collection.mjs', 'context.mjs', 'delivery.mjs', 'native.mjs', 'forms.mjs'}
fixture = '<!doctype html><form action="/login" method="post"><input autocomplete="username"><input type="password" autocomplete="current-password"><button>Entrar</button></form>'
with sync_playwright() as p:
    browser = p.chromium.launch(channel='msedge', headless=True)
    page = browser.new_page()
    unexpected, logs = [], []
    def route(item):
        url = urlparse(item.request.url)
        if url.scheme != 'https' or url.hostname != 'example.invalid':
            unexpected.append(item.request.url)
            item.abort()
        elif url.path.rsplit('/', 1)[-1] in modules:
            item.fulfill(path=str(root / url.path.rsplit('/', 1)[-1]), content_type='text/javascript')
        else:
            item.fulfill(body=fixture, content_type='text/html')
    page.route('**/*', route)
    page.expose_function('nativeExchange', native_exchange)
    page.on('console', lambda message: logs.append(message.text))
    for variant in (['ok'] if args.host else ['ok', 'afterNative', 'afterFocus']):
        page.goto('https://example.invalid/test')
        outcome = page.evaluate("""async({config,variant})=>{
          const {collectAndFill}=await import('/collection.mjs');
          const {inspectForm}=await import('/forms.mjs');
          const target=inspectForm(location.origin);
          const source=config?.page||{tabId:7,windowId:2,frameId:0,documentId:'doc-collection',origin:location.origin,form:target};
          const {form,...metadata}=source;
          const pending={id:config?.ticket||'a'.repeat(32),context:{...metadata,pinnedWindow:true,expiresAt:Date.now()+30000},target:form};
          window.submissions=0;window.focusedSource=false;
          document.addEventListener('submit',event=>{submissions++;event.preventDefault()});
          const api={tabs:{query:async()=>[{id:source.tabId,windowId:source.windowId}],get:async()=>({windowId:source.windowId,url:location.href})},
            windows:{get:async()=>({id:source.windowId,focused:focusedSource}),update:async()=>{focusedSource=true;if(variant==='afterFocus')document.forms[0].action='/changed';}},
            scripting:{executeScript:async request=>{
              if(request.world!=='ISOLATED'||request.target.tabId!==source.tabId||request.target.documentIds[0]!==source.documentId)throw Error('wrong target');
              if(request.args?.length===4)window.injectedCredential=request.args[3];
              return [{frameId:0,documentId:source.documentId,result:request.func(...(request.args||[]))}];
            }},runtime:{sendNativeMessage(host,request,callback){
              if(host!=='studio.eyrax.diagnostic')throw Error('wrong host');
              nativeExchange(request).then(reply=>{window.wire=reply;if(variant==='afterNative')document.forms[0].action='/changed';callback(reply)})
                .catch(()=>{api.runtime.lastError={message:'native rejected'};callback();delete api.runtime.lastError});
            }}};
          try{return await collectAndFill(api,config?.pairing||'fictitious',pending,()=>true)}catch{return false}
        }""", {'config': config, 'variant': variant})
        assert outcome == (variant == 'ok'), variant
        assert page.evaluate('submissions') == 0
        if variant == 'ok':
            assert page.locator('[autocomplete=username]').input_value() == 'synthetic-user'
            assert page.locator('[type=password]').input_value() == 'fictitious-password'
        else:
            assert page.locator('[autocomplete=username]').input_value() == ''
            assert page.locator('[type=password]').input_value() == ''
        assert page.evaluate("wire.password==='' && (!window.injectedCredential || injectedCredential.password==='')")
    assert not unexpected
    assert not any('fictitious-password' in message for message in logs)
    browser.close()
print('PASS: collection modules -> real Edge DOM, no submit, references cleared; browser APIs ADAPTED; host ' + ('REAL' if args.host else 'MOCKED'))
