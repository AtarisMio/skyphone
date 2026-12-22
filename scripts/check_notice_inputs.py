"""Check the reviewed dependency inventory and optional Android native payload."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DARWIN = ("aarch64-apple-darwin", "x86_64-apple-darwin")
WINDOWS = "x86_64-pc-windows-msvc"
# Stream 1.3.10, verified against the upstream Git blobs in commit 37b8867.
NATIVE = {
    "arm64-v8a": "4e9d2df81f7db6d184a9d0024e6f9825c6325c3ee54a8d61ef657f02ef8d85e7",
    "armeabi-v7a": "5c4e33201809f56eb41ead202000f7ba8afa0a87ce159af96d18d940622c5c78",
    "x86": "2e3e1e743682038363bca30aeb2e09230883aba653e3e411c9a7f7cc85516ddb",
    "x86_64": "36272820d42b34f29fed7a11a4eecccedee3bfe86c45f280e0be5c5b246f133d",
}


def check_rust():
    index = (ROOT / "LICENSES/Rust.txt").read_text(encoding="utf-8").split("\n\n")[1]
    reviewed = {(entry.split()[0], license_id) for entry, license_id in
                (line.split(" | ") for line in index.splitlines())}
    current = set()
    for desktop in (False, True):
        targets = (*DARWIN, WINDOWS)
        if not desktop:
            targets += ("x86_64-unknown-linux-gnu",)
        for target in targets:
            command = ["cargo", "tree", "--locked", "--target", target, "--edges", "normal",
                       "--prefix", "none", "--format", "{p}|{l}"]
            if desktop:
                command.extend(["--manifest-path", "app/src-tauri/Cargo.toml"])
            elif target in DARWIN:
                command.extend(["--features", "ios"])
            for line in subprocess.check_output(command, cwd=ROOT, text=True).splitlines():
                package, license_id = line.removesuffix(" (*)").rsplit("|", 1)
                name, version = package.split()[:2]
                if name not in {"skyphone", "skyphone-app"}:
                    current.add((name + "-" + version.removeprefix("v"), license_id))
    if current != reviewed:
        raise SystemExit(f"Review new entries {sorted(current - reviewed)} "
                         f"and stale entries {sorted(reviewed - current)}")
    print(f"Matched {len(current)} Rust package versions and license expressions")


def check_android(path):
    prefix = "jni" if path.suffix == ".aar" else "lib"
    expected = {f"{prefix}/{abi}/libjingle_peerconnection_so.so": digest
                for abi, digest in NATIVE.items()}
    with zipfile.ZipFile(path) as archive:
        names = [name for name in archive.namelist() if name.endswith(".so")]
        if sorted(names) != sorted(expected):
            raise SystemExit(f"Review changed native inventory in {path}: {names}")
        for name in names:
            if hashlib.sha256(archive.read(name)).hexdigest() != expected[name]:
                raise SystemExit(f"Review changed library in {path}: {name}")
    print(f"Matched all four native libraries in {path.name}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archives", type=Path, nargs="*", help="Stream AAR or universal APK")
    args = parser.parse_args()
    check_rust()
    for archive in args.archives:
        check_android(archive)
