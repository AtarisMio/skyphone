"""Production App Link adapter. All inputs here must be public registration data."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

import notices

PIN = Path(__file__).with_name("android-login.sha256")
UNAPPROVED = "UNAPPROVED"
HOST = "skyphone.dev"
CALLBACK = "/oauth/android/callback"
ANDROID = "{http://schemas.android.com/apk/res/android}"
PACKAGE = "com.skyphone.overlay"


def registration():
    client = os.getenv("ANDROID_PUBLIC_CLIENT_ID", "")
    redirect = os.getenv("ANDROID_PUBLIC_REDIRECT", "")
    if (not re.fullmatch(r"[A-Za-z0-9._-]{1,256}", client)
            or re.search(r"mock|fake|sample|fixture|placeholder|dummy|example|debug|localhost|sandbox|test|^sk-", client, re.I)
            or redirect != f"https://{HOST}{CALLBACK}"):
        raise ValueError("Missing or invalid public Android registration")
    return client, redirect


def fingerprint(pair):
    return hashlib.sha256("\n".join(pair).encode("ascii")).hexdigest()


def approved():
    pair = registration()
    if PIN.read_text().strip() != fingerprint(pair):
        raise ValueError("Android registration does not match the reviewed production pin")
    return pair


def disabled():
    if os.getenv("ANDROID_PUBLIC_CLIENT_ID", "") or os.getenv("ANDROID_PUBLIC_REDIRECT", ""):
        raise ValueError("Unapproved Android login pin forbids client registration values")
    if PIN.read_text().strip() != UNAPPROVED:
        raise ValueError("Android login pin is not UNAPPROVED; supply the reviewed registration")
    return "", ""


def configured():
    if PIN.read_text().strip() == UNAPPROVED:
        return disabled()
    return approved()


def check_manifest(xml):
    app = ET.fromstring(xml).find("application")
    def require(ok):
        if not ok:
            raise ValueError("Missing, disabled or incorrect Android App Link")

    require(app is not None and app.get(ANDROID + "enabled", "true") == "true")
    main = PACKAGE + ".MainActivity"
    require(any(a.get(ANDROID + "name") == main and a.get(ANDROID + "enabled", "true") == "true"
                for a in app.findall("activity")))
    aliases = [a for a in app.findall("activity-alias")
               if a.get(ANDROID + "name") == PACKAGE + ".ChatGptCallback"]
    require(len(aliases) == 1)
    alias = aliases[0]
    require(alias.get(ANDROID + "targetActivity") == main)
    require(all(alias.get(ANDROID + key) == "true" for key in ("exported", "enabled")))
    filters = alias.findall("intent-filter")
    require(len(filters) == 1 and filters[0].get(ANDROID + "autoVerify") == "true")
    intent = filters[0]
    require([a.get(ANDROID + "name") for a in intent.findall("action")] == ["android.intent.action.VIEW"])
    require({c.get(ANDROID + "name") for c in intent.findall("category")} ==
            {"android.intent.category.DEFAULT", "android.intent.category.BROWSABLE"})
    require([data.attrib for data in intent.findall("data")] == [
        {ANDROID + "scheme": "https", ANDROID + "host": HOST, ANDROID + "path": CALLBACK}])


def check_manifest_disabled(xml):
    app = ET.fromstring(xml).find("application")
    if app is None or app.get(ANDROID + "enabled", "true") != "true":
        raise ValueError("Missing or disabled Android application")
    main = PACKAGE + ".MainActivity"
    if not any(a.get(ANDROID + "name") == main and a.get(ANDROID + "enabled", "true") == "true"
               for a in app.findall("activity")):
        raise ValueError("Missing or disabled Android MainActivity")
    aliases = [a for a in app.findall("activity-alias")
               if a.get(ANDROID + "name") == PACKAGE + ".ChatGptCallback"]
    if len(aliases) != 1 or aliases[0].get(ANDROID + "targetActivity") != main \
            or aliases[0].get(ANDROID + "enabled", "true") != "false":
        raise ValueError("Expected disabled Android ChatGptCallback alias")


def check_code_disabled(code):
    literals = re.findall(r'^\s*const-string(?:/jumbo)? \w+, "([^"]*)"', code, re.M)
    escaped_notice = "".join(f"\\u{ord(c):04x}" for c in "当前版本尚未开放登录")
    if (not re.search(r'^\s*const-string(?:/jumbo)? \w+, ""', code, re.M)
            or "https://auth.openai.com/api/accounts/authorize" in literals
            or "https://auth.openai.com/api/accounts/oauth/token" in literals
            or f"https://{HOST}{CALLBACK}" in literals
            or ("当前版本尚未开放登录" not in code and escaped_notice not in code)):
        raise ValueError("APK sign-in is not cleanly disabled")


def check_code(code, launcher, oidc, pair):
    # Kotlin inlines both BuildConfig strings into the actual sign-in class.
    literals = re.findall(r'^\s*const-string(?:/jumbo)? \w+, "([^"]*)"', code, re.M)
    if (not all(value in literals for value in pair)
            or "SignIn;->start(" not in launcher or "SignIn;->receive(" not in launcher
            or "ChatGptOidc;->authorize(" not in code
            or '"https://auth.openai.com/api/accounts/authorize"' not in oidc
            or '"https://auth.openai.com/api/accounts/oauth/token"' not in oidc
            or "Lcom/nimbusds/jose/crypto/RSASSAVerifier;" not in oidc
            or "DomainVerificationManager;->getDomainVerificationUserState(" not in code):
        raise ValueError("APK sign-in implementation or public registration mismatch")


def inspect(apk, pair):
    tool = Path(os.environ["ANDROID_HOME"]) / "cmdline-tools/latest/bin/apkanalyzer"

    def read(*args):
        return subprocess.check_output([tool, *args, apk], text=True, stderr=subprocess.PIPE)

    def dex(name):
        return read("dex", "code", "--class", PACKAGE + "." + name)

    notices.verify(Path(apk))
    if pair == ("", ""):
        check_manifest_disabled(read("manifest", "print"))
        check_code_disabled(dex("net.SignIn"))
        return
    check_manifest(read("manifest", "print"))
    check_code(dex("net.SignIn"), dex("MainActivity"), dex("net.ChatGptOidc"), pair)


def main():
    if sys.argv[1:] == ["fingerprint"]:
        print(fingerprint(registration()))
        return
    client, redirect = configured()
    if sys.argv[1] == "build":
        env = dict(os.environ, ORG_GRADLE_PROJECT_skyphoneChatGptClientId=client,
                   ORG_GRADLE_PROJECT_skyphoneChatGptRedirect=redirect)
        subprocess.run(["scripts/release/android.sh", "build"], env=env, check=True)
        inspect("android/app/build/outputs/apk/release/app-release-unsigned.apk", (client, redirect))
    elif sys.argv[1] == "verify":
        inspect(sys.argv[2], (client, redirect))
    else:
        raise ValueError("Expected build, verify or fingerprint")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
    except (OSError, subprocess.CalledProcessError, ET.ParseError):
        sys.exit("Android login build or APK inspection failed")
