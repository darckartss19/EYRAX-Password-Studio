"""Installed Opera GX extension + real native messaging. Isolated profile, temporary owned HKCU key only."""
import argparse
from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import uuid
import winreg
from playwright.sync_api import sync_playwright, expect

KEY = r'Software\Google\Chrome\NativeMessagingHosts\studio.eyrax.diagnostic'
VIEWS = [winreg.KEY_WOW64_32KEY, winreg.KEY_WOW64_64KEY]

def read_registration(hive, view):
    try:
        with winreg.OpenKey(hive, KEY, 0, winreg.KEY_READ | view) as key:
            try:
                value = winreg.QueryValueEx(key, '')[0]
            except FileNotFoundError:
                value = None
            return value, winreg.QueryInfoKey(key)[:2]
    except FileNotFoundError:
        return None

def require_absent():
    for hive in [winreg.HKEY_CURRENT_USER, winreg.HKEY_LOCAL_MACHINE]:
        for view in VIEWS:
            if read_registration(hive, view) is not None:
                raise RuntimeError('An EYRAX host registration already exists; test refuses to replace it.')

def validate_host(manifest_path, extension_id, expected_hash):
    if not re.fullmatch('[a-p]{32}', extension_id) or not re.fullmatch('[0-9a-fA-F]{64}', expected_hash):
        raise RuntimeError('Explicit extension ID and expected binary SHA256 required.')
    manifest_path = manifest_path.resolve(strict=True)
    manifest = json.loads(manifest_path.read_text(encoding='utf-8-sig'))
    if (set(manifest) != {'name', 'description', 'path', 'type', 'allowed_origins'} or
        manifest['name'] != 'studio.eyrax.diagnostic' or manifest['type'] != 'stdio' or
        not isinstance(manifest['description'], str) or not manifest['description'] or len(manifest['description']) > 2048 or
        manifest['allowed_origins'] != [f'chrome-extension://{extension_id}/']):
        raise RuntimeError('Unexpected host manifest schema or origin.')
    binary = Path(manifest['path'])
    if (not binary.is_absolute() or str(binary).startswith('\\\\') or
        binary.resolve(strict=True) != manifest_path.parent / 'eyrax-native-host.exe'):
        raise RuntimeError('Host must be the local prepared binary beside its manifest.')
    if hashlib.sha256(binary.read_bytes()).hexdigest() != expected_hash.lower():
        raise RuntimeError('Native host hash differs from the independently supplied build hash.')
    body = b'{"action":"status","version":1}'
    result = subprocess.run([str(binary), f'chrome-extension://{extension_id}/'],
                            input=struct.pack('=I', len(body)) + body, capture_output=True, timeout=3)
    if result.returncode or result.stderr or len(result.stdout) < 5:
        raise RuntimeError('Prepared host rejected its exact extension origin.')
    size = struct.unpack('=I', result.stdout[:4])[0]
    if size != len(result.stdout) - 4 or json.loads(result.stdout[4:]) != {
        'version': 1, 'state': 'diagnostic_only', 'vault_connected': False
    }:
        raise RuntimeError('Prepared host did not return the fixed status response.')
    return manifest_path

@contextmanager
def temporary_registration(manifest_path, receipt):
    require_absent()
    created = []
    state = {'key': KEY, 'hive': 'HKCU', 'manifest': str(manifest_path), 'state': 'preparing', 'views': created}
    receipt.write_text(json.dumps(state, indent=2), encoding='utf-8')
    try:
        for view in VIEWS:
            existing = read_registration(winreg.HKEY_CURRENT_USER, view)
            # HKCU may share the same physical key between registry views.
            if existing is not None:
                if existing != (str(manifest_path), (0, 1)) or not created:
                    raise RuntimeError('Registration changed during test setup; refusing overwrite.')
                continue
            with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, KEY, 0, winreg.KEY_READ | winreg.KEY_WRITE | view) as key:
                if winreg.QueryInfoKey(key)[:2] != (0, 0):
                    raise RuntimeError('Registration is occupied; refusing overwrite.')
                created.append(view)
                state['state'] = 'allocated'
                receipt.write_text(json.dumps(state, indent=2), encoding='utf-8')
                winreg.SetValueEx(key, '', 0, winreg.REG_SZ, str(manifest_path))
            state['state'] = 'active'
            receipt.write_text(json.dumps(state, indent=2), encoding='utf-8')
        yield
    finally:
        conflict = False
        for view in reversed(created):
            current = read_registration(winreg.HKEY_CURRENT_USER, view)
            if current is None:
                continue
            if current not in [(str(manifest_path), (0, 1)), (None, (0, 0))]:
                conflict = True
                continue
            winreg.DeleteKeyEx(winreg.HKEY_CURRENT_USER, KEY, view, 0)
        state['state'] = 'retained_conflict' if conflict else 'removed'
        receipt.write_text(json.dumps(state, indent=2), encoding='utf-8')
        if conflict:
            raise RuntimeError('Registration changed externally; retained instead of deleting another owner value.')
        require_absent()

@contextmanager
def managed_registration(manifest_path, receipt, extension_id, expected_hash):
    """Exercise the user-facing installer instead of the test-only registry helper."""
    require_absent()
    manager = Path(__file__).resolve().with_name('manage-host.ps1')
    def invoke(action):
        shell = shutil.which('pwsh')
        if not shell:
            raise RuntimeError('PowerShell 7 is required for the installer integration test.')
        command = [shell, '-NoProfile', '-NonInteractive', '-File', str(manager),
                   '-Action', action, '-Manifest', str(manifest_path)]
        if action == 'Install':
            command += ['-ExtensionId', extension_id, '-ExpectedSha256', expected_hash]
        result = subprocess.run(command, capture_output=True, timeout=15)
        if result.returncode:
            raise RuntimeError('User-facing registration command failed.')
    try:
        invoke('Install')
        yield
    finally:
        invoke('Remove')
        source = manifest_path.with_name('eyrax-registration.json')
        receipt.write_bytes(source.read_bytes())
        require_absent()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--opera', type=Path, required=True)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--extension-id', required=True)
    parser.add_argument('--expected-sha256', required=True)
    parser.add_argument('--work-dir', type=Path, required=True)
    parser.add_argument('--use-install-script', action='store_true')
    args = parser.parse_args()
    manifest = validate_host(args.manifest, args.extension_id, args.expected_sha256)
    require_absent()
    profile = args.work_dir.resolve(strict=True) / ('opera-native-' + str(uuid.uuid4()))
    profile.mkdir()
    receipt = profile / 'native-host-test-receipt.json'
    extension = Path(__file__).resolve().parent
    with sync_playwright() as p:
        context = p.chromium.launch_persistent_context(str(profile), executable_path=str(args.opera),
            headless=True, timeout=15000, ignore_default_args=['--disable-extensions'],
            args=['--disable-extensions-except=' + str(extension), '--load-extension=' + str(extension),
                  '--no-first-run', '--no-default-browser-check', '--enable-automation'])
        try:
            session = context.browser.new_browser_cdp_session()
            arguments = session.send('Browser.getBrowserCommandLine')['arguments']
            actual_profiles = [Path(value.split('=', 1)[1].strip('"')).resolve() for value in arguments if value.startswith('--user-data-dir=')]
            assert actual_profiles == [profile.resolve()]
            product = session.send('Browser.getVersion')['product']
            session.detach()
            page = context.new_page()
            page.goto('opera://extensions', timeout=15000)
            item = page.locator('extensions-item#' + args.extension_id)
            item.wait_for(state='attached', timeout=15000)
            observed = item.evaluate('(e)=>({id:e.id,name:e.data.name,version:e.data.version,state:e.data.state})')
            assert 'EYRAX' in observed['name'] and observed['state'] == 'ENABLED'
            page.goto(f'chrome-extension://{args.extension_id}/popup.html', timeout=15000)
            expect(page.locator('#extension-id')).to_have_text(args.extension_id)
            permissions = page.evaluate('()=>chrome.permissions.getAll()')
            assert set(permissions['permissions']) == {'activeTab', 'scripting', 'nativeMessaging'}
            assert permissions.get('origins', []) == []
            page.locator('#host').click()
            expect(page.locator('#host-status')).to_contain_text('Host no disponible')
            registration = (managed_registration(manifest, receipt, args.extension_id, args.expected_sha256)
                            if args.use_install_script else temporary_registration(manifest, receipt))
            with registration:
                page.locator('#host').click()
                expect(page.locator('#host-status')).to_contain_text('Host diagnóstico conectado', timeout=10000)
                reply = page.evaluate("""()=>new Promise(resolve=>chrome.runtime.sendNativeMessage('studio.eyrax.diagnostic',
                    {action:'status',version:1},reply=>resolve({reply,error:chrome.runtime.lastError?.message||null})))""")
                assert reply == {'reply': {'version': 1, 'state': 'diagnostic_only', 'vault_connected': False}, 'error': None}
                page.screenshot(path=str(profile / 'opera-native-connected.png'), full_page=True)
            page.locator('#host').click()
            expect(page.locator('#host-status')).to_contain_text('Host no disponible')
            print(json.dumps({'result': 'PASS', 'extension': observed, 'nativeMessaging': 'REAL',
                              'registrationManager': 'manage-host.ps1' if args.use_install_script else 'temporary test helper',
                              'registration': 'removed', 'profile': str(profile),
                              'profileCommandLineVerified': True, 'browserProduct': product,
                              'manifestPermissions': permissions}, ensure_ascii=False))
        finally:
            context.close()

if __name__ == '__main__':
    main()
