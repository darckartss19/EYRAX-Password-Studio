"""Fail-closed checks before invoking compilers or handling a real signing key."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class InstallerScriptTests(unittest.TestCase):
    def setUp(self):
        self.repo = Path(__file__).resolve().parents[3]
        self.work = Path(os.environ["EYRAX_TEST_WORK"]).resolve(strict=True)
        self.temp = Path(tempfile.mkdtemp(prefix="installer-script-", dir=self.work))
        self.key = self.temp / "dummy-key.txt"
        self.key.write_text("not a real private key", encoding="utf-8")
        self.public = self.temp / "dummy-public.txt"
        self.public.write_text("YWJj", encoding="utf-8")
        self.destination = self.temp / "out"

    def tearDown(self):
        self.assertTrue(self.temp.resolve().is_relative_to(self.work))
        for item in self.temp.iterdir():
            if item.is_file():
                item.unlink()
            else:
                item.rmdir()
        self.temp.rmdir()

    def check_rejection(self, message, **overrides):
        arguments = dict(
            WorkDirectory=self.work,
            DestinationDirectory=self.destination,
            TauriCli=sys.executable,
            PrivateKeyPath=self.key,
            PublicKeyPath=self.public,
            Version="0.1.1-test.1",
        )
        arguments.update(overrides)
        command = [shutil.which("pwsh"), "-NoProfile", "-NonInteractive", "-File",
                   str(self.repo / "apps/tauri/build-installer-test-windows.ps1")]
        for name, value in arguments.items():
            command.extend(["-" + name, str(value)])
        result = subprocess.run(command, capture_output=True, encoding="utf-8", errors="replace", timeout=20)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(message, result.stdout + result.stderr)

    def test_requires_canonical_test_version(self):
        for version in ("0.1.1", "../0.1.1-test.1", "1.0.0-test.1+meta", "01.1.1-test.1", "١.١.١-test.1"):
            with self.subTest(version=version):
                self.check_rejection("Usa una versión de prueba", Version=version)

    def test_refuses_existing_destination(self):
        self.destination.mkdir()
        self.check_rejection("El destino ya existe")

    def test_refuses_private_key_inside_repository(self):
        self.check_rejection("La clave privada debe estar fuera del repositorio", PrivateKeyPath=self.repo / "apps/tauri/src-tauri/icons/icon.ico")

    def test_refuses_directory_as_key(self):
        self.check_rejection("Clave no regular", PrivateKeyPath=self.temp)

    def test_bounds_public_key_before_reading(self):
        self.public.write_text("x" * 4097, encoding="utf-8")
        self.check_rejection("Clave pública demasiado grande")

    def test_refuses_invalid_public_key_format(self):
        self.public.write_text("invalid key", encoding="utf-8")
        self.check_rejection("Formato de clave pública no admitido")


if __name__ == "__main__":
    unittest.main()
