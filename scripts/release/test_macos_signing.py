"""Exercise the CI keychain lifecycle with fixtures and no Apple credentials."""
import base64
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class SigningTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        root = Path(directory.name)
        self.temp = root / "runner temp"
        self.temp.mkdir()
        self.search = root / "search-list"
        self.original = '    "/original keychain/login.keychain-db"\n    "/another.keychain-db"\n'
        self.search.write_text(self.original)
        self.env = dict(PATH=f"{root}:{os.environ['PATH']}", RUNNER_TEMP=str(self.temp),
                        SEARCH_LIST=str(self.search),
                        MACOS_CERTIFICATE_BASE64=base64.b64encode(b"fixture-certificate").decode(),
                        MACOS_CERTIFICATE_PASSWORD="fixture-password", APPLE_TEAM_ID="TEAM123456",
                        APPLE_ID="fixture-apple@example.org",
                        APPLE_APP_SPECIFIC_PASSWORD="fixture-app-password")
        self.stub(root / "security", """
case "$1" in
  list-keychains)
    test "$2 $3" = "-d user"
    if [[ $# = 3 ]]; then
      cat "$SEARCH_LIST"
    else
      test "$4" = -s
      shift 4
      printf '    "%s"\\n' "$@" > "$SEARCH_LIST"
    fi
    ;;
  create-keychain) touch "$4" ;;
  import) test "$(cat "$2")" = fixture-certificate ;;
  find-identity)
    test "$#" = 4
    grep -q 'skyphone-sign.*build.keychain-db' "$SEARCH_LIST"
    echo '  1) AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA "Developer ID Application: Test (TEAM123456)"'
    ;;
  delete-keychain) rm "$2" ;;
esac
""")
        self.stub(root / "xcrun", """
test "$1 $2 $3" = "notarytool store-credentials skyphone-notary"
test "$4" = --keychain
test -f "$5"
test "$6" = --validate
test "$7 $8" = "--apple-id fixture-apple@example.org"
test "$9 ${10}" = "--team-id TEAM123456"
test "${11} ${12}" = "--password fixture-app-password"
test -z "${APPLE_ID:-}${APPLE_APP_SPECIFIC_PASSWORD:-}${APPLE_TEAM_ID:-}"
echo "Validating $8"
echo "Authentication for $8" >&2
exit "${FAKE_STATUS:-0}"
""")
        self.stub(root / "python3", """
test "$2" = scripts/release/macos_notarize.py
test "$3" = release-assets
test -f "$MACOS_SIGNING_KEYCHAIN"
grep -Fq "$MACOS_SIGNING_KEYCHAIN" "$SEARCH_LIST"
test "${#MACOS_SIGNING_IDENTITY}" = 40
test "$MACOS_NOTARY_PROFILE" = skyphone-notary
test -z "${MACOS_CERTIFICATE_PASSWORD:-}${MACOS_CERTIFICATE_BASE64:-}"
test -z "${APPLE_ID:-}${APPLE_APP_SPECIFIC_PASSWORD:-}${APPLE_TEAM_ID:-}"
test "$(umask)" = 0022
echo ready
""")

    def stub(self, path, body):
        path.write_text("#!/bin/bash\nset -eu\n" + body)
        path.chmod(0o700)

    def invoke(self, **env):
        result = subprocess.run(["/bin/bash", "scripts/release/macos_signing.sh", "release-assets"],
                                env={**self.env, **env}, text=True, capture_output=True)
        self.assertEqual(list(self.temp.iterdir()), [])
        self.assertEqual(self.search.read_text(), self.original)
        self.assertNotIn("fixture-", result.stdout + result.stderr)
        return result

    def test_app_specific_password(self):
        result = self.invoke()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout.strip(), "ready")

    def test_wrong_team_or_invalid_credentials_stop_packaging(self):
        for config in ({"APPLE_TEAM_ID": "OTHER"}, {"FAKE_STATUS": "3"}, {"APPLE_ID": ""},
                       {"APPLE_APP_SPECIFIC_PASSWORD": ""}):
            with self.subTest(config=config):
                result = self.invoke(**config)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("ready", result.stdout)
