"""Sign and notarize the Mac packages in a verified desktop release directory."""
import argparse
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tarfile
import tempfile

import notices
from prepare import inventory, stage, version


def unpack(archive, dest, members):
    # Only write the known files of the current flat Tauri bundle or CLI.
    missing = set(members)
    with tarfile.open(archive, "r:gz") as tar:
        for item in tar:
            if item.isdir():
                continue
            if not item.isfile() or item.name not in missing:
                raise ValueError(f"Unexpected or duplicate member in {archive.name}: {item.name}")
            missing.remove(item.name)
            path = dest / item.name
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("xb") as out:
                shutil.copyfileobj(tar.extractfile(item), out)
            path.chmod(0o755 if item.mode & 0o111 else 0o644)
    if missing:
        raise ValueError(f"Missing files in {archive.name}: {sorted(missing)}")


def run(*args):
    return subprocess.check_output(args)


def sign(path, identity, keychain, *options):
    run("codesign", "--force", "--timestamp", "--keychain", keychain,
        "--sign", identity, *options, path)
    run("codesign", "--verify", "--strict", path)


def submit(path, keychain, profile):
    result = json.loads(run("xcrun", "notarytool", "submit", path, "--wait", "--timeout", "30m",
                            "--output-format", "json", "--keychain", keychain,
                            "--keychain-profile", profile))
    print(f"{path.name}: {result['status']} ({result['id']})", flush=True)
    if result["status"] != "Accepted":
        raise RuntimeError(f"Apple did not accept {path.name} ({result['id']})")


def staple(path):
    run("xcrun", "stapler", "staple", path)
    run("xcrun", "stapler", "validate", path)
    run("codesign", "--verify", "--strict", path)


def notarize(assets):
    identity = os.environ["MACOS_SIGNING_IDENTITY"]
    keychain = os.environ["MACOS_SIGNING_KEYCHAIN"]
    profile = os.environ["MACOS_NOTARY_PROFILE"]
    if not re.fullmatch(r"[0-9a-fA-F]{40}", identity) or not keychain or not profile:
        raise ValueError("Expected a signing identity fingerprint, keychain and notary profile")

    v = version()
    names = [n for n in inventory(v) if not n.endswith(".apk")]
    if {p.name for p in assets.iterdir()} != {*names, "SHA256SUMS.txt"} or any(
            p.is_symlink() or not p.is_file() for p in assets.iterdir()):
        raise ValueError("Expected a complete desktop release of regular files")

    licenses = notices.expected_files()
    resources = {"skyphone.app/Contents/Resources/" + name for name in licenses}
    app_files = resources | {"skyphone.app/Contents/" + name for name in (
        "Info.plist", "_CodeSignature/CodeResources", "Resources/icon.icns", "MacOS/skyphone-app")}
    options = ("--options", "runtime", "--entitlements", "app/src-tauri/Entitlements.plist")

    with tempfile.TemporaryDirectory(dir=assets.parent) as tmp:
        root = Path(tmp)
        payload, raw, final = root / "payload", root / "raw", root / "final"
        raw.mkdir()
        builds = []
        for arch, cpu, triple in (("aarch64", "arm64", "aarch64"), ("x64", "x86_64", "x86_64")):
            bundle = payload / arch / "desktop"
            cli = payload / arch / "cli"
            app = bundle / "skyphone.app"
            app_tar = f"skyphone_{v}_{arch}.app.tar.gz"
            cli_tar = f"skyphone-v{v}-{triple}-apple-darwin.tar.gz"
            unpack(assets / app_tar, bundle, app_files)
            unpack(assets / cli_tar, cli, {*licenses, "skyphone", "README.md"})
            notices.directory(app / "Contents/Resources")
            notices.directory(cli)
            info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
            if (info["CFBundleIdentifier"], info["CFBundleExecutable"],
                    info["CFBundleShortVersionString"]) != ("com.skyphone.desktop", "skyphone-app", v):
                raise ValueError(f"Unexpected bundle in {app_tar}")
            for binary in (app / "Contents/MacOS/skyphone-app", cli / "skyphone"):
                run("lipo", binary, "-verify_arch", cpu)
            sign(app, identity, keychain, *options)
            sign(cli / "skyphone", identity, keychain, *options, "--identifier", "com.skyphone.cli")
            builds.append((app, cli, app_tar, cli_tar, f"skyphone_{v}_{arch}.dmg"))

        # Apple issues a ticket for every nested executable. Standalone Mach-O
        # tools use the online ticket. Staple the apps before building the DMGs.
        archive = root / "Skyphone.zip"
        run("ditto", "-c", "-k", "--norsrc", "--keepParent", payload, archive)
        submit(archive, keychain, profile)
        for app, cli, app_tar, cli_tar, image in builds:
            staple(app)
            run("scripts/release/archive.sh", raw / app_tar, app.parent, app.name)
            run("scripts/release/archive.sh", raw / cli_tar, cli, "skyphone", "LICENSE",
                "LICENSES", "README.md")
            (app.parent / "Applications").symlink_to("/Applications")
            dmg = raw / image
            run("hdiutil", "create", "-volname", "Skyphone", "-fs", "HFS+", "-format", "UDZO",
                "-srcfolder", app.parent, dmg)
            sign(dmg, identity, keychain)
            submit(dmg, keychain, profile)
            staple(dmg)
            for name in (app_tar, cli_tar, image):
                notices.verify(raw / name)

        # Do not replace any assets until both architectures have passed.
        changed = [p.name for p in raw.iterdir()]
        for name in names:
            if "windows" in name or "linux" in name or name.endswith((".exe", ".msi")):
                shutil.copyfile(assets / name, raw / name)
        stage(raw, final, names)
        for name in [*changed, "SHA256SUMS.txt"]:
            (final / name).replace(assets / name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("assets", type=Path)
    notarize(parser.parse_args().assets.resolve())
