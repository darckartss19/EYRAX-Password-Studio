import hashlib
import tempfile
import unittest
from pathlib import Path

from prepare_inventory import InvalidInventory, PROJECT, prepare


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.data = b"synthetic release artifact"
        (self.root / "beta.apk").write_bytes(self.data)
        self.item = {"file": "beta.apk", "platform": "android", "version": "0.1.11-local", "sha256": hashlib.sha256(self.data).hexdigest()}

    def receipt(self, item=None):
        return {"project": PROJECT, "artifacts": [dict(self.item if item is None else item)]}

    def test_verified_inventory_is_always_manual_and_has_no_local_paths(self):
        result = prepare(self.receipt(), self.root)
        self.assertFalse(result["automatic_installation"])
        self.assertFalse(result["signature_verified"])
        self.assertEqual(result["artifacts"][0]["bytes"], len(self.data))
        self.assertNotIn(str(self.root), str(result))

    def test_modified_artifact_is_rejected(self):
        (self.root / "beta.apk").write_bytes(b"changed after verification")
        with self.assertRaises(InvalidInventory):
            prepare(self.receipt(), self.root)

    def test_paths_and_alternate_streams_are_rejected(self):
        for name in ["../beta.apk", "sub/beta.apk", r"sub\beta.apk", r"C:\beta.apk", "beta.apk:secret"]:
            with self.subTest(name=name), self.assertRaises(InvalidInventory):
                prepare(self.receipt({**self.item, "file": name}), self.root)

    def test_foreign_project_and_install_flags_are_rejected(self):
        for receipt in [{**self.receipt(), "project": "https://gitlab.com/other/project"}, {**self.receipt(), "automatic_installation": True}]:
            with self.assertRaises(InvalidInventory):
                prepare(receipt, self.root)

    def test_duplicate_platform_or_wrong_extension_is_rejected(self):
        with self.assertRaises(InvalidInventory):
            prepare({"project": PROJECT, "artifacts": [self.item, self.item]}, self.root)
        with self.assertRaises(InvalidInventory):
            prepare(self.receipt({**self.item, "platform": "windows-x86_64"}), self.root)

    def test_unknown_fields_malformed_hash_and_versions_are_rejected(self):
        for item in [{**self.item, "token": "must never enter release metadata"}, {**self.item, "sha256": "0"}, {**self.item, "version": "latest"}, {**self.item, "version": "01.2.3"}]:
            with self.assertRaises(InvalidInventory):
                prepare(self.receipt(item), self.root)

    def test_missing_files_and_non_object_receipts_are_rejected(self):
        (self.root / "beta.apk").unlink()
        with self.assertRaises(InvalidInventory):
            prepare(self.receipt(), self.root)
        for receipt in [None, [], {"project": PROJECT, "artifacts": []}]:
            with self.assertRaises(InvalidInventory):
                prepare(receipt, self.root)


if __name__ == "__main__":
    unittest.main()
