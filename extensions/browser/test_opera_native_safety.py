"""Registration safety tests use a fake registry, never the real browser registration."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import winreg
import test_opera_native as subject

WORK = Path(__file__).resolve().parents[4] / 'work'

class Key:
    def __init__(self, view): self.view = view
    def __enter__(self): return self
    def __exit__(self, *_): pass

class Safety(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory(dir=WORK)
        self.addCleanup(self.folder.cleanup)
        self.root = Path(self.folder.name)

    def test_wrong_binary_hash_fails_before_execution(self):
        binary = self.root / 'eyrax-native-host.exe'
        binary.write_bytes(b'MZ-fictitious-test-only')
        manifest = self.root / 'studio.eyrax.diagnostic.json'
        manifest.write_text(json.dumps({'name':'studio.eyrax.diagnostic','description':'test','type':'stdio',
            'path':str(binary),'allowed_origins':['chrome-extension://'+'a'*32+'/']}),encoding='utf-8')
        with patch.object(subject.subprocess, 'run') as run:
            with self.assertRaises(RuntimeError): subject.validate_host(manifest,'a'*32,'0'*64)
            run.assert_not_called()

    def test_existing_registration_is_never_overwritten(self):
        with patch.object(subject,'read_registration',return_value=('other-manifest',(0,1))), \
             patch.object(winreg,'CreateKeyEx') as create:
            with self.assertRaises(RuntimeError):
                with subject.temporary_registration(self.root/'manifest.json',self.root/'receipt.json'): pass
            create.assert_not_called()

    def test_failed_default_value_write_removes_allocated_empty_key(self):
        registry = {}
        def read(hive,view):
            if hive != winreg.HKEY_CURRENT_USER or view not in registry: return None
            return registry[view],(0,0 if registry[view] is None else 1)
        def create(_hive,_path,_reserved,access):
            view=access & (winreg.KEY_WOW64_32KEY | winreg.KEY_WOW64_64KEY)
            registry[view]=None
            return Key(view)
        def remove(_hive,_path,view,_reserved): del registry[view]
        with patch.object(subject,'read_registration',side_effect=read), \
             patch.object(winreg,'CreateKeyEx',side_effect=create), \
             patch.object(winreg,'QueryInfoKey',return_value=(0,0,0)), \
             patch.object(winreg,'SetValueEx',side_effect=OSError('simulated write failure')), \
             patch.object(winreg,'DeleteKeyEx',side_effect=remove):
            with self.assertRaises(OSError):
                with subject.temporary_registration(self.root/'manifest.json',self.root/'receipt.json'): pass
        self.assertEqual(registry,{})

    def test_cleanup_retains_registration_changed_by_another_owner(self):
        registry = {}
        def read(hive,view):
            if hive != winreg.HKEY_CURRENT_USER or view not in registry: return None
            return registry[view],(0,0 if registry[view] is None else 1)
        def create(_hive,_path,_reserved,access):
            view=access & (winreg.KEY_WOW64_32KEY | winreg.KEY_WOW64_64KEY)
            registry[view]=None
            return Key(view)
        def write(key,_name,_reserved,_kind,value): registry[key.view]=value
        def remove(_hive,_path,view,_reserved): del registry[view]
        receipt=self.root/'receipt.json'
        with patch.object(subject,'read_registration',side_effect=read), \
             patch.object(winreg,'CreateKeyEx',side_effect=create), \
             patch.object(winreg,'QueryInfoKey',return_value=(0,0,0)), \
             patch.object(winreg,'SetValueEx',side_effect=write), \
             patch.object(winreg,'DeleteKeyEx',side_effect=remove):
            with self.assertRaises(RuntimeError):
                with subject.temporary_registration(self.root/'manifest.json',receipt):
                    registry[subject.VIEWS[0]]='another-owner-manifest'
        self.assertEqual(registry,{subject.VIEWS[0]:'another-owner-manifest'})
        self.assertEqual(json.loads(receipt.read_text())['state'],'retained_conflict')

if __name__ == '__main__': unittest.main()
