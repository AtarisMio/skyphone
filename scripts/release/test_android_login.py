import os
from unittest import TestCase
from unittest.mock import patch

import android_login as login


PAIR = ("client_a12Z39", "https://skyphone.dev/oauth/android/callback")
MANIFEST = """<manifest xmlns:android="http://schemas.android.com/apk/res/android">
<application>
  <activity android:name="com.skyphone.overlay.MainActivity"/>
  <activity-alias android:name="com.skyphone.overlay.ChatGptCallback"
      android:targetActivity="com.skyphone.overlay.MainActivity"
      android:exported="true" android:enabled="true">
    <intent-filter android:autoVerify="true">
      <action android:name="android.intent.action.VIEW"/>
      <category android:name="android.intent.category.DEFAULT"/>
      <category android:name="android.intent.category.BROWSABLE"/>
      <data android:scheme="https" android:host="skyphone.dev" android:path="/oauth/android/callback"/>
    </intent-filter>
  </activity-alias>
</application></manifest>"""
SIGN_IN = f"""const-string v1, "{PAIR[0]}"
const-string v2, "{PAIR[1]}"
ChatGptOidc;->authorize(
DomainVerificationManager;->getDomainVerificationUserState("""
MAIN = "SignIn;->start( SignIn;->receive("
OIDC = '''"https://auth.openai.com/api/accounts/authorize"
"https://auth.openai.com/api/accounts/oauth/token"
Lcom/nimbusds/jose/crypto/RSASSAVerifier;'''


class AndroidLoginTest(TestCase):
    def test_registration(self):
        with patch.dict(os.environ, ANDROID_PUBLIC_CLIENT_ID=PAIR[0], ANDROID_PUBLIC_REDIRECT=PAIR[1]), \
                patch.object(login, "PIN") as pin:
            pin.read_text.return_value = login.fingerprint(PAIR)
            self.assertEqual(login.approved(), PAIR)
            pin.read_text.return_value = "UNAPPROVED"
            with self.assertRaises(ValueError):
                login.approved()
            pin.read_text.return_value = login.fingerprint(("other", PAIR[1]))
            with self.assertRaises(ValueError):
                login.approved()

    def test_disabled_mode(self):
        disabled_manifest = MANIFEST.replace('android:enabled="true"', 'android:enabled="false"', 1)
        login.check_manifest_disabled(disabled_manifest)
        with self.assertRaises(ValueError):
            login.check_manifest_disabled(MANIFEST)
        escaped = "".join(f"\\u{ord(c):04x}" for c in "当前版本尚未开放登录")
        login.check_code_disabled(f'    const-string v1, ""\n    const-string p1, "{escaped}"')
        for bad in ('const-string p1, "ok"',
                    f'const-string v1, ""\nconst-string v0, "https://auth.openai.com/api/accounts/authorize"\nconst-string p1, "{escaped}"',
                    f'const-string v1, ""\nconst-string v0, "https://skyphone.dev/oauth/android/callback"\nconst-string p1, "{escaped}"'):
            with self.assertRaises(ValueError):
                login.check_code_disabled(bad)
        with patch.dict(os.environ, {}, clear=True), patch.object(login, "PIN") as pin:
            pin.read_text.return_value = "UNAPPROVED"
            self.assertEqual(login.configured(), ("", ""))
            with patch.dict(os.environ, ANDROID_PUBLIC_CLIENT_ID=PAIR[0]):
                with self.assertRaises(ValueError):
                    login.configured()
            pin.read_text.return_value = login.fingerprint(PAIR)
            with self.assertRaises(ValueError):
                login.configured()
            with patch.dict(os.environ, ANDROID_PUBLIC_CLIENT_ID=PAIR[0], ANDROID_PUBLIC_REDIRECT=PAIR[1]):
                self.assertEqual(login.configured(), PAIR)

    def test_missing_or_mock(self):
        for client in ("", "mock-client", "DEBUG", "test_user", "sandbox", "fake", "sk-private"):
            with patch.dict(os.environ, ANDROID_PUBLIC_CLIENT_ID=client, ANDROID_PUBLIC_REDIRECT=PAIR[1]):
                with self.assertRaises(ValueError):
                    login.registration()

    def test_wrong_redirect(self):
        for redirect in ("", "http://localhost:1455/auth/callback", "https://127.0.0.1/oauth/android/callback",
                         PAIR[1] + "?code=value", PAIR[1].replace("skyphone.dev", "skyphone.dev.example")):
            with patch.dict(os.environ, ANDROID_PUBLIC_CLIENT_ID=PAIR[0], ANDROID_PUBLIC_REDIRECT=redirect):
                with self.assertRaises(ValueError):
                    login.registration()

    def test_manifest(self):
        login.check_manifest(MANIFEST)
        for marker in ("enabled", "exported", "autoVerify", "ChatGptCallback", "BROWSABLE",
                       "skyphone.dev", "oauth/android/callback", "MainActivity"):
            with self.subTest(marker=marker), self.assertRaises(ValueError):
                login.check_manifest(MANIFEST.replace(marker, "other", 1))

    def test_implementation(self):
        login.check_code(SIGN_IN, MAIN, OIDC, PAIR)
        for args in [(SIGN_IN.replace(PAIR[0], "mock"), MAIN, OIDC),
                     (SIGN_IN.replace(PAIR[1], "localhost"), MAIN, OIDC),
                     (SIGN_IN, "", OIDC), (SIGN_IN, MAIN, "mock"),
                     (SIGN_IN.replace("DomainVerificationManager", "stub"), MAIN, OIDC)]:
            with self.assertRaises(ValueError):
                login.check_code(*args, PAIR)
