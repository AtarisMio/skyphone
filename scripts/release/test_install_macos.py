"""Check upgrade and rollback without touching the real Applications directory."""
import hashlib
import io
from pathlib import Path
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import install_macos as mac


class InstallTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.app = self.root / "Applications" / "skyphone.app"
        self.app.parent.mkdir()
        self.archive = self.root / "skyphone_0.3.1_aarch64.app.tar.gz"
        self.package()
        self.previous = self.root / "manual" / "skyphone.app"
        self.previous.mkdir(parents=True)
        self.old()
        for name, fn in (("identity", self.identity), ("require_idle", lambda path: None)):
            mock = patch.object(mac, name, side_effect=fn)
            mock.start()
            self.addCleanup(mock.stop)
        if sys.platform != "darwin":
            # Exercise the real atomic swap on Macs. Other CI hosts only test the policy.
            mock = patch.object(mac, "exchange", side_effect=self.exchange)
            mock.start()
            self.addCleanup(mock.stop)

    def old(self):
        self.app.mkdir()
        (self.app / "version").write_text("old")

    def package(self, name="skyphone.app/version", *, symlink=False):
        with tarfile.open(self.archive, "w:gz") as out:
            item = tarfile.TarInfo(name)
            if symlink:
                item.type = tarfile.SYMTYPE
                item.linkname = str(self.app)
                out.addfile(item)
            else:
                item.size = 3
                out.addfile(item, io.BytesIO(b"new"))
        self.sha = hashlib.sha256(self.archive.read_bytes()).hexdigest()

    @staticmethod
    def identity(path):
        return ("team", (path / "version").read_text())

    @staticmethod
    def exchange(left, right):
        tmp = left.with_name("exchange")
        left.rename(tmp)
        right.rename(left)
        tmp.rename(right)

    def check_only(self, version):
        self.assertEqual(list(self.app.parent.iterdir()), [self.app])
        self.assertEqual((self.app / "version").read_text(), version)
        self.assertTrue(self.previous.is_dir())
        self.assertTrue(self.archive.is_file())

    def install(self):
        mac.install(self.archive, self.sha, self.app)

    def test_upgrade_and_repeat(self):
        self.install()
        self.check_only("new")
        inode = self.app.stat().st_ino
        self.install()
        self.check_only("new")
        self.assertEqual(self.app.stat().st_ino, inode)

    def test_first_install(self):
        self.app.rename(self.root / "old")
        self.install()
        self.check_only("new")

    def test_failed_postflight_restores_old_app(self):
        def fail_new(path):
            if path == self.app and (path / "version").read_text() == "new":
                raise RuntimeError("postflight")
            return self.identity(path)

        mac.identity.side_effect = fail_new
        with self.assertRaisesRegex(RuntimeError, "postflight"):
            self.install()
        self.check_only("old")

    def test_failed_first_install(self):
        self.app.rename(self.root / "old")
        mac.identity.side_effect = lambda path: ("team", "changed" if path == self.app else "new")
        with self.assertRaises(RuntimeError):
            self.install()
        self.assertEqual(list(self.app.parent.iterdir()), [])

    def test_cancelled_upgrade(self):
        mac.require_idle.side_effect = KeyboardInterrupt
        with self.assertRaises(KeyboardInterrupt):
            self.install()
        self.check_only("old")

    def test_different_team(self):
        mac.identity.side_effect = lambda path: ("other" if path == self.app else "team", "hash")
        with self.assertRaisesRegex(ValueError, "team"):
            self.install()
        self.check_only("old")

    def test_failed_swap_preserves_existing_app(self):
        with patch.object(mac, "exchange", side_effect=OSError("busy")):
            with self.assertRaisesRegex(OSError, "busy"):
                self.install()
        self.check_only("old")

    def test_failed_rollback_reports_and_preserves_the_old_app(self):
        mac.identity.side_effect = [("team", "new"), ("team", "old"), RuntimeError("postflight")]
        swap = mac.exchange

        def only_once(left, right):
            if (left / "version").read_text() == "old":
                raise OSError("busy")
            swap(left, right)

        with patch.object(mac, "exchange", side_effect=only_once):
            with self.assertRaisesRegex(RuntimeError, "Restore") as error:
                self.install()
        old, = self.app.parent.glob(".skyphone-*.noindex/skyphone.app")
        self.assertIn(str(old), str(error.exception))
        self.assertEqual((old / "version").read_text(), "old")

    def test_release_entry_point(self):
        checksum = self.root / "SHA256SUMS.txt"
        checksum.write_text(f"{self.sha}  {self.archive.name}\n")
        with patch.object(mac, "APP", self.app), patch.object(sys, "argv", ["install", str(self.archive)]):
            mac.main()
        self.check_only("new")

    def test_checksum(self):
        self.sha = "0" * 64
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            self.install()
        self.check_only("old")

    def test_bad_archive_member(self):
        for name, link in [("skyphone.app/../../other", False), ("other.app/file", False),
                           ("skyphone.app/link", True)]:
            with self.subTest(member=name):
                self.package(name, symlink=link)
                with self.assertRaises(ValueError):
                    self.install()
                self.check_only("old")

    def test_symlink_destination(self):
        old = self.app.rename(self.root / "existing")
        self.app.symlink_to(old, target_is_directory=True)
        with self.assertRaises(ValueError):
            self.install()
        self.assertTrue(self.app.is_symlink())
        self.check_only("old")
