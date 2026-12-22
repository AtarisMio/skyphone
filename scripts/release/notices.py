"""Check the actual packaged license files against the reviewed checkout."""
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import zipfile


def expected_files():
    files = {"LICENSE": Path("LICENSE").read_bytes()}
    files.update({p.as_posix(): p.read_bytes() for p in Path("LICENSES").rglob("*") if p.is_file()})
    if not files["LICENSE"].startswith(b"MIT License") or "LICENSES/README.md" not in files \
            or len(files) < 3 or not all(files.values()):
        raise ValueError("Incomplete source notices")
    return files


def compare(entries, prefix):
    expected = expected_files()
    seen = set()
    for name, read in entries:
        if not name.startswith(prefix):
            continue
        key = name[len(prefix):]
        if key != "LICENSE" and not key.startswith("LICENSES/"):
            continue
        if key in seen or key not in expected or read() != expected[key]:
            raise ValueError(f"Unexpected, duplicate or modified license file: {name}")
        seen.add(key)
    if seen != expected.keys():
        raise ValueError(f"Missing license files: {sorted(expected.keys() - seen)}")


def directory(root):
    entries = ((p.relative_to(root).as_posix(), p.read_bytes)
               for p in root.rglob("*") if p.is_file() and not p.is_symlink())
    compare(entries, "")


def verify(path):
    if path.suffix in (".apk", ".zip"):
        with zipfile.ZipFile(path) as archive:
            compare(((p.filename, lambda: archive.read(p)) for p in archive.infolist()
                     if not p.is_dir()), "assets/" if path.suffix == ".apk" else "")
    elif path.name.endswith(".tar.gz"):
        prefix = "skyphone.app/Contents/Resources/" if path.name.endswith(".app.tar.gz") else ""
        with tarfile.open(path) as archive:
            compare(((p.name, lambda: archive.extractfile(p).read()) for p in archive if p.isfile()), prefix)
    elif path.suffix == ".dmg":
        with tempfile.TemporaryDirectory() as mount:
            subprocess.run(["hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint",
                            mount, path], check=True)
            try:
                directory(Path(mount) / "skyphone.app/Contents/Resources")
            finally:
                subprocess.run(["hdiutil", "detach", mount], check=True)
    elif path.suffix in (".msi", ".exe"):
        with tempfile.TemporaryDirectory() as dest:
            if path.suffix == ".msi":
                subprocess.run(["msiexec.exe", "/a", path.resolve(), "/qn", f"TARGETDIR={dest}"], check=True)
            else:
                subprocess.run(["7z", "x", "-y", f"-o{dest}", path], check=True)
            roots = [p.parent for p in Path(dest).rglob("LICENSES") if p.is_dir()]
            if len(roots) != 1:
                raise ValueError("Expected one installer resource directory")
            directory(roots[0])
    else:
        raise ValueError(f"Unknown package format: {path}")
    print(f"Verified packaged notices in {path.name}")


if __name__ == "__main__":
    for pattern in sys.argv[1:]:
        matches = list(Path().glob(pattern))
        if len(matches) != 1:
            sys.exit(f"Expected exactly one package matching {pattern}")
        verify(matches[0])
