from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import notices


class NoticesTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.files = {"LICENSE": b"MIT License", "LICENSES/README.md": b"index",
                      "LICENSES/dependency/NOTICE": b"attribution"}
        mock = patch.object(notices, "expected_files", return_value=self.files)
        mock.start()
        self.addCleanup(mock.stop)

    def test_cli_and_apk(self):
        for suffix, prefix in (("zip", ""), ("apk", "assets/")):
            path = self.root / f"sample.{suffix}"
            with zipfile.ZipFile(path, "w") as out:
                for name, data in self.files.items():
                    out.writestr(prefix + name, data)
            notices.verify(path)

    def write_notices(self, base):
        for name, data in self.files.items():
            (base / name).parent.mkdir(parents=True, exist_ok=True)
            (base / name).write_bytes(data)

    def test_desktop_and_cli(self):
        for suffix, prefix in (("tar.gz", ""), ("app.tar.gz", "skyphone.app/Contents/Resources/")):
            path = self.root / f"sample.{suffix}"
            base = self.root / prefix
            self.write_notices(base)
            notices.directory(base)
            if sys.platform == "darwin":
                subprocess.run(["xattr", "-w", "dev.skyphone.test", "attribution",
                                base / "LICENSES/dependency/NOTICE"], check=True)
            members = ["skyphone.app"] if prefix else ["LICENSE", "LICENSES"]
            subprocess.run(["scripts/release/archive.sh", path, self.root, *members], check=True)
            notices.verify(path)
            with tarfile.open(path) as archive:
                self.assertEqual({m.name for m in archive if m.isfile()},
                                 {prefix + name for name in self.files})

    def test_real_sidecar_is_not_silently_dropped(self):
        self.write_notices(self.root)
        (self.root / "LICENSES/._unexpected").write_bytes(b"unexpected")
        path = self.root / "sample.tar.gz"
        subprocess.run(["scripts/release/archive.sh", path, self.root, "LICENSE", "LICENSES"], check=True)
        with self.assertRaises(ValueError):
            notices.verify(path)

    def test_missing_changed_and_misplaced(self):
        for override in (None, b"edited", b""):
            with zipfile.ZipFile(self.root / "sample.apk", "w") as out:
                for name, data in self.files.items():
                    if name.endswith("NOTICE"):
                        if override is None:
                            continue
                        data = override
                    out.writestr("assets/" + name, data)
            with self.assertRaises(ValueError):
                notices.verify(self.root / "sample.apk")
        with self.assertRaises(ValueError):
            notices.compare([(name, lambda: data) for name, data in self.files.items()], "assets/")
