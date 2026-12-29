"""Rebuild the offline XCTest source bundle from an unmodified npm tarball.

curl -fLO https://registry.npmjs.org/appium-webdriveragent/-/appium-webdriveragent-9.15.3.tgz
python3 scripts/vendor_wda.py appium-webdriveragent-9.15.3.tgz
"""
import gzip
import hashlib
import io
from pathlib import Path
import sys
import tarfile

ROOT = Path(__file__).resolve().parent.parent
SHA256 = "966623d20d70b2e6de520ea3e8deca1fec8cc98d46ba1ab524b21e64bc1b7353"
INCLUDE = {"Configurations", "PrivateHeaders", "WebDriverAgent.xcodeproj",
           "WebDriverAgentLib", "WebDriverAgentRunner", "LICENSE"}
NOTICES = {
    "LICENSE": "WebDriverAgent",
    "WebDriverAgentLib/Vendor/CocoaHTTPServer/LICENSE": "CocoaHTTPServer",
    "WebDriverAgentLib/Vendor/RoutingHTTPServer/LICENSE": "RoutingHTTPServer",
}


def replace(data, old, new, count=1):
    if data.count(old) != count:
        raise ValueError(f"Unexpected WDA source around {old!r}")
    return data.replace(old, new)


def customize(name, data):
    if name == "WebDriverAgent.xcodeproj/project.pbxproj":
        data = replace(data, b"PRODUCT_BUNDLE_IDENTIFIER = com.facebook.WebDriverAgentRunner;",
                       b'PRODUCT_BUNDLE_IDENTIFIER = "dev.skyphone.$(DEVELOPMENT_TEAM).WebDriverAgentRunner";', 4)
    elif name == "WebDriverAgentLib/Routing/FBWebServer.m":
        # USB capture supplies the video. No WDA MJPEG server, LAN or browser access.
        data = replace(data, b"  [self initScreenshotsBroadcaster];\n", b"")
        data = replace(data, b"  [self.server setRouteQueue:",
                       b'  [self.server setInterface:@"127.0.0.1"];\n  [self.server setRouteQueue:')
        data = replace(data, b"NSRange serverPortRange = FBConfiguration.bindingPortRange;",
                       b"NSRange serverPortRange = NSMakeRange(8100, 1);")
        data = b"".join(line for line in data.splitlines(keepends=True)
                        if b"setDefaultHeader:@\"Access-Control-" not in line)
    return data


def main(source):
    blob = Path(source).read_bytes()
    if hashlib.sha256(blob).hexdigest() != SHA256:
        raise ValueError("Expected the original appium-webdriveragent 9.15.3 npm package")
    destination = ROOT / "src/ios/vendor/WebDriverAgent-9.15.3.tar.gz"
    with tarfile.open(fileobj=io.BytesIO(blob)) as upstream, \
            gzip.GzipFile(destination, "wb", mtime=0) as gz, \
            tarfile.open(fileobj=gz, mode="w") as bundle:
        for entry in sorted(upstream, key=lambda e: e.name):
            name = entry.name.removeprefix("package/")
            if not entry.isfile() or name.split("/")[0] not in INCLUDE:
                continue
            data = customize(name, upstream.extractfile(entry).read())
            if name in NOTICES:
                (ROOT / f"LICENSES/{NOTICES[name]}.txt").write_bytes(data)
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mtime = entry.mtime
            bundle.addfile(info, io.BytesIO(data))


if __name__ == "__main__":
    main(sys.argv[1])
