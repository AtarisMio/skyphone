"""Exercise both Mac release layouts offline, without signing keys or Apple access."""
import hashlib
import io
import os
from pathlib import Path
import plistlib
import subprocess
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import macos_notarize as mac


def archive(path, files):
    with tarfile.open(path, "w:gz") as out:
        for name, data in files.items():
            item = tarfile.TarInfo(name)
            item.size = len(data)
            out.addfile(item, io.BytesIO(data))


class MacReleaseTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.assets = root / "assets"
        raw = root / "raw"
        raw.mkdir()
        self.v = mac.version()
        self.names = [n for n in mac.inventory(self.v) if not n.endswith(".apk")]
        license_files = {"LICENSE": b"MIT", "LICENSES/README.md": b"notice"}
        info = dict(CFBundleIdentifier="com.skyphone.desktop", CFBundleExecutable="skyphone-app",
                    CFBundleShortVersionString=self.v)
        self.bundle = {"skyphone.app/Contents/Resources/" + k: v for k, v in license_files.items()}
        self.bundle.update({"skyphone.app/Contents/Info.plist": plistlib.dumps(info),
                            "skyphone.app/Contents/_CodeSignature/CodeResources": b"ad hoc",
                            "skyphone.app/Contents/MacOS/skyphone-app": b"app",
                            "skyphone.app/Contents/Resources/icon.icns": b"icon"})
        for name in self.names:
            if name.endswith(".app.tar.gz"):
                archive(raw / name, self.bundle)
            elif name.endswith("darwin.tar.gz"):
                archive(raw / name, {**license_files, "README.md": b"readme", "skyphone": b"cli"})
            else:
                (raw / name).write_bytes(name.encode())
        mac.stage(raw, self.assets, self.names)
        self.before = self.snapshot()
        self.submitted = []
        for mock in (patch.dict(os.environ, MACOS_SIGNING_IDENTITY="b" * 40,
                                MACOS_SIGNING_KEYCHAIN="temporary", MACOS_NOTARY_PROFILE="profile"),
                     patch.object(mac.notices, "expected_files", return_value=license_files),
                     patch.object(mac.notices, "verify"),
                     patch.object(mac, "run", side_effect=self.tool)):
            mock.start()
            self.addCleanup(mock.stop)

    def snapshot(self):
        return {p.name: p.read_bytes() for p in self.assets.iterdir()}

    def tool(self, *args):
        if args[:2] == ("codesign", "--force"):
            self.assertIn("--timestamp", args)
            self.assertNotIn("--keychain", args)
            self.assertEqual(args[args.index("--sign") + 1], "b" * 40)
            path = args[-1]
            if path.suffix != ".dmg":
                self.assertIn("runtime", args)
                self.assertIn("app/src-tauri/Entitlements.plist", args)
            if path.suffix == ".app":
                path = path / "Contents/MacOS/skyphone-app"
            path.write_bytes(path.read_bytes() + b"-signed")
        elif args[:3] == ("xcrun", "notarytool", "submit"):
            self.assertIn("--wait", args)
            self.assertEqual(args[args.index("--keychain") + 1], "temporary")
            self.assertIn("profile", args)
            self.submitted.append(args[3].name)
            return b'{"status":"Accepted","id":"test"}'
        elif args[:3] == ("xcrun", "stapler", "staple"):
            self.assertIn(args[-1].suffix, (".app", ".dmg"))
            if args[-1].suffix == ".app":
                (args[-1] / "Contents/CodeResources").write_bytes(b"ticket")
        elif args[0] == "scripts/release/archive.sh":
            subprocess.run(args, check=True)
        elif args[0] == "hdiutil":
            self.assertTrue((args[-2] / "Applications").is_symlink())
            self.assertEqual((args[-2] / "skyphone.app/Contents/CodeResources").read_bytes(), b"ticket")
            args[-1].write_bytes(b"DMG")

    def test_both_architectures_signed_notarized_and_rehashed(self):
        mac.notarize(self.assets)
        self.assertEqual(self.submitted, ["Skyphone.zip", f"skyphone_{self.v}_aarch64.dmg",
                                        f"skyphone_{self.v}_x64.dmg"])
        after = self.snapshot()
        for name in self.names:
            path = self.assets / name
            if name.endswith(".app.tar.gz"):
                with tarfile.open(path) as t:
                    self.assertEqual(t.extractfile("skyphone.app/Contents/CodeResources").read(), b"ticket")
                    self.assertEqual(t.extractfile("skyphone.app/Contents/MacOS/skyphone-app").read(),
                                     b"app-signed")
            elif name.endswith("darwin.tar.gz"):
                with tarfile.open(path) as t:
                    self.assertEqual(t.extractfile("skyphone").read(), b"cli-signed")
            elif name.endswith(".dmg"):
                self.assertEqual(after[name], b"DMG-signed")
            else:
                self.assertEqual(after[name], self.before[name])
        self.assertEqual(after["SHA256SUMS.txt"].decode().splitlines(), [
            f"{hashlib.sha256(after[name]).hexdigest()}  {name}" for name in self.names])

    def test_rejection_of_last_image_leaves_all_files_unchanged(self):
        def reject(*args):
            if args[:3] == ("xcrun", "notarytool", "submit") and args[3].name.endswith("_x64.dmg"):
                return b'{"status":"Invalid","id":"rejected"}'
            return self.tool(*args)
        mac.run.side_effect = reject
        with self.assertRaisesRegex(RuntimeError, "rejected"):
            mac.notarize(self.assets)
        self.assertEqual(self.snapshot(), self.before)

    def test_rejects_unexpected_bundle_before_signing(self):
        self.bundle["skyphone.app/Contents/MacOS/other"] = b"unexpected"
        archive(self.assets / self.names[1], self.bundle)
        with self.assertRaisesRegex(ValueError, "Unexpected"):
            mac.notarize(self.assets)
        mac.run.assert_not_called()

    def test_traversal_links_and_missing_members(self):
        path = self.assets / self.names[1]
        for name, kind in (("../outside", tarfile.REGTYPE), ("file", tarfile.SYMTYPE),
                           ("file", tarfile.LNKTYPE), ("file", tarfile.DIRTYPE)):
            with self.subTest(name=name, kind=kind):
                with tarfile.open(path, "w:gz") as t:
                    member = tarfile.TarInfo(name)
                    member.type, member.linkname = kind, "../outside"
                    t.addfile(member)
                with self.assertRaises(ValueError):
                    mac.unpack(path, self.assets / "out", {"file"})
                self.assertFalse((self.assets / "outside").exists())

    def test_rejects_ad_hoc_identity(self):
        with patch.dict(os.environ, MACOS_SIGNING_IDENTITY="-"):
            with self.assertRaises(ValueError):
                mac.notarize(self.assets)
        mac.run.assert_not_called()
