"""Real UniFFI DLL integration via generated Python, not an Android runtime test."""
from pathlib import Path
import argparse
import tempfile
import unittest
import eyrax_mobile as core

parser=argparse.ArgumentParser()
parser.add_argument('--work-dir',type=Path,required=True)
args=parser.parse_args()
work=args.work_dir.resolve(strict=True)

class MobileFfi(unittest.TestCase):
    def setUp(self):
        self.folder=tempfile.TemporaryDirectory(dir=work,prefix='mobile-ffi-')
        self.root=Path(self.folder.name).resolve(strict=True)
        assert self.root.is_relative_to(work)
        self.addCleanup(self.folder.cleanup)
        self.vault=core.MobileVault(str(self.root))
        self.addCleanup(lambda:self.vault.lock(True))

    def test_real_library_round_trip_and_approval(self):
        self.vault.create('initial.eyrax',b'synthetic-ffi-master')
        entry=self.vault.add_login('Synthetic FFI','user','https://example.invalid',b'fictitious-original')
        summary=self.vault.summary()
        self.assertNotIn('fictitious-original',repr(summary))
        self.assertFalse(hasattr(summary.entries[0],'password'))
        proposed=self.vault.propose(entry,['Bosque','Luna','Rio'],28,True)
        self.assertEqual(len(proposed),28)
        self.assertEqual(self.vault.reveal(entry),b'fictitious-original')
        self.vault.finish(False)
        self.assertEqual(self.vault.summary().revision,summary.revision)
        proposed=self.vault.propose(entry,['Bosque','Luna','Rio'],28,True)
        self.vault.finish(True)
        self.assertEqual(self.vault.reveal(entry),proposed)
        self.vault.save('confirmed.eyrax')
        with self.assertRaises(core.MobileError): self.vault.save('confirmed.eyrax')
        payload=(self.root/'confirmed.eyrax').read_bytes()
        self.assertTrue(payload.startswith(b'EYRAX01'))
        self.assertNotIn(proposed,payload)
        self.vault.lock(False)
        with self.assertRaises(core.MobileError): self.vault.reveal(entry)
        with self.assertRaises(core.MobileError): self.vault.open('confirmed.eyrax',b'incorrect-master')
        self.vault.open('confirmed.eyrax',b'synthetic-ffi-master')
        self.assertEqual(self.vault.reveal(entry),proposed)

    def test_paths_and_background_protection(self):
        for name in ['../outside.eyrax','/outside.eyrax','sub/file.eyrax','sub\\file.eyrax','.hidden.eyrax']:
            with self.assertRaises(core.MobileError.InvalidPath): self.vault.create(name,b'synthetic-ffi-master')
        self.vault.create('local.eyrax',b'synthetic-ffi-master')
        entry=self.vault.add_login('Background','user','https://example.invalid',b'fictitious-password')
        with self.assertRaises(core.MobileError): self.vault.propose(entry,['only-one'],28,True)
        with self.assertRaises(core.MobileError): self.vault.lock(False)
        self.vault.suspend()
        with self.assertRaises(core.MobileError): self.vault.reveal(entry)
        with self.assertRaises(core.MobileError): self.vault.resume(b'incorrect-master')
        self.vault.resume(b'synthetic-ffi-master')
        self.assertTrue(self.vault.summary().dirty)
        self.assertEqual(self.vault.reveal(entry),b'fictitious-password')

if __name__=='__main__':unittest.main(argv=[__file__])
