"""Install a notarized Skyphone .app.tar.gz from a release and its SHA256SUMS.txt."""
import argparse
import ctypes
import hashlib
import os
from pathlib import Path
import platform
import plistlib
import shutil
import signal
import subprocess
import tarfile
import tempfile

APP = Path("/Applications/skyphone.app")
BINARY = Path("Contents/MacOS/skyphone-app")


def unpack(archive, sha256, root):
    with archive.open("rb") as source:
        if hashlib.file_digest(source, "sha256").hexdigest() != sha256:
            raise ValueError("Release SHA-256 mismatch")
        source.seek(0)
        with tarfile.open(fileobj=source, mode="r:gz") as bundle:
            for item in bundle:
                parts = Path(item.name).parts
                if (parts[:1] != (APP.name,) or ".." in parts or
                        not (item.isfile() or item.isdir())):
                    raise ValueError(f"Unexpected archive entry: {item.name}")
                bundle.extract(item, root, filter="data")


def identity(app):
    info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
    if (info["CFBundleIdentifier"], info["CFBundleExecutable"]) != ("com.skyphone.desktop", BINARY.name):
        raise ValueError(f"Not a Skyphone app: {app}")

    def run(*args):
        return subprocess.check_output(args, stderr=subprocess.STDOUT, text=True, timeout=90)

    run("/usr/bin/codesign", "--verify", "--deep", "--strict", app)
    run("/usr/bin/lipo", app / BINARY, "-verify_arch", platform.machine())
    run("/usr/bin/xcrun", "stapler", "validate", app)
    if "source=Notarized Developer ID" not in run("/usr/sbin/spctl", "--assess", "-vv", "-t", "exec", app):
        raise ValueError(f"Expected a notarized Developer ID app: {app}")
    details = run("/usr/bin/codesign", "--display", "--verbose=4", app)
    fields = dict(line.split("=", 1) for line in details.splitlines() if "=" in line)
    return fields["TeamIdentifier"], fields["CDHash"]


def require_idle(app):
    names = subprocess.check_output(["/bin/ps", "-axww", "-o", "comm="], text=True)
    if str(app / BINARY) in names:
        raise RuntimeError("Quit Skyphone before updating")


def exchange(left, right):
    # Darwin's renamex_np(RENAME_SWAP) keeps the installed path present throughout.
    rename = ctypes.CDLL(None, use_errno=True).renamex_np
    rename.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint)
    rename_swap = 0x00000002
    if rename(os.fsencode(left), os.fsencode(right), rename_swap):
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error))


def install(archive, sha256, dest):
    if dest.is_symlink():
        raise ValueError(f"Refusing to replace a symlink: {dest}")
    root = Path(tempfile.mkdtemp(prefix=".skyphone-", suffix=".noindex", dir=dest.parent))
    staged = root / APP.name
    cleanup = True
    try:
        unpack(archive, sha256, root)
        new = identity(staged)
        upgrade = dest.exists()
        if upgrade:
            current = identity(dest)
            if current[0] != new[0]:
                raise ValueError("Signing team changed")
            if current == new:
                return
            require_idle(dest)
            exchange(staged, dest)
        else:
            staged.rename(dest)

        try:
            if identity(dest) != new:
                raise RuntimeError("Installed app differs from the verified release")
        except BaseException:
            if upgrade:
                # If even rollback fails, never delete the last good copy.
                cleanup = False
                try:
                    exchange(staged, dest)
                except OSError as exc:
                    raise RuntimeError(f"Restore the previous app from {staged}") from exc
                cleanup = True
            else:
                dest.rename(staged)
            raise
    finally:
        if cleanup:
            shutil.rmtree(root)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    archive = parser.parse_args().archive
    sums = archive.with_name("SHA256SUMS.txt").read_text().splitlines()
    digests = [line[:64] for line in sums if line[64:] == "  " + archive.name]
    if len(digests) != 1:
        parser.error(f"Expected one checksum for {archive.name} in SHA256SUMS.txt")
    install(archive, digests[0], APP)
    print(f"Verified {APP}")


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, signal.default_int_handler)
    main()
