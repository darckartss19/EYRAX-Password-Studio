import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

MARKER = b"__TAURI_BUNDLE_TYPE_VAR_UNK"


class NsisPayloadTests(unittest.TestCase):
    def setUp(self):
        self.work = Path(os.environ["EYRAX_TEST_WORK"]).resolve(strict=True)
        self.temp = Path(tempfile.mkdtemp(prefix="nsis-payload-", dir=self.work))
        self.script = Path(__file__).resolve().with_name("check-nsis-payload.ps1")
        self.reference = self.temp / "reference.exe"
        self.installed = self.temp / "installed.exe"
        self.original = b"header" + MARKER + b"payload"
        self.patched = b"header" + MARKER[:-3] + b"NSSpayload"
        self.reference.write_bytes(self.original)
        self.installed.write_bytes(self.patched)

    def tearDown(self):
        self.assertTrue(self.temp.resolve().is_relative_to(self.work))
        for path in self.temp.iterdir():
            path.unlink()
        self.temp.rmdir()

    def run_check(self):
        command = [shutil.which("pwsh"), "-NoProfile", "-NonInteractive", "-File",
                   str(self.script), "-ReferenceExecutable", str(self.reference),
                   "-InstalledExecutable", str(self.installed)]
        return subprocess.run(command, capture_output=True, encoding="utf-8", errors="replace", timeout=20)

    def assert_rejection(self, message):
        result = self.run_check()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(message, result.stderr)

    def test_only_expected_bundle_marker_is_changed_in_memory(self):
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)
        data = json.loads(result.stdout)
        self.assertTrue(data["Matches"])
        self.assertEqual(data["ExpectedNsisSHA256"], hashlib.sha256(self.patched).hexdigest().upper())
        self.assertEqual(self.reference.read_bytes(), self.original)
        self.assertEqual(self.installed.read_bytes(), self.patched)

    def test_rejects_another_changed_byte(self):
        self.installed.write_bytes(self.patched + b"x")
        self.assert_rejection("Installed payload mismatch")

    def test_rejects_missing_marker(self):
        self.reference.write_bytes(b"no marker")
        self.assert_rejection("Unknown bundle marker")

    def test_rejects_multiple_markers(self):
        self.reference.write_bytes(MARKER + self.original)
        self.assert_rejection("Multiple bundle markers")

    def test_rejects_already_typed_reference(self):
        self.reference.write_bytes(self.patched)
        self.assert_rejection("Unknown bundle marker")

    def test_handles_literal_paths_with_shell_metacharacters(self):
        renamed = self.reference.with_name("O'Brien $([int]1+1); reference.exe")
        self.reference.rename(renamed)
        self.reference = renamed
        renamed = self.installed.with_name("installed O'Brien; $([int]1+1).exe")
        self.installed.rename(renamed)
        self.installed = renamed
        result = self.run_check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(json.loads(result.stdout)["Matches"])


if __name__ == "__main__":
    unittest.main()
