#!/bin/bash
# Runs only in the macos-release job, after compilation and package checks.
set +x
set -euo pipefail
umask 077

: "${RUNNER_TEMP:?Missing runner temp directory}"
: "${MACOS_CERTIFICATE_BASE64:?Missing Developer ID Application PKCS#12}"
: "${MACOS_CERTIFICATE_PASSWORD:?Missing PKCS#12 password}"
: "${APPLE_TEAM_ID:?Missing Apple team ID}"
: "${APPLE_ID:?Missing developer Apple ID}"
: "${APPLE_APP_SPECIFIC_PASSWORD:?Missing Apple app-specific password}"

# Do not pass the raw credentials to the packaging process or its children.
export -n MACOS_CERTIFICATE_BASE64 MACOS_CERTIFICATE_PASSWORD APPLE_TEAM_ID \
  APPLE_ID APPLE_APP_SPECIFIC_PASSWORD

original_keychains=$(security list-keychains -d user)
private_dir=$(mktemp -d "$RUNNER_TEMP/skyphone-sign.XXXXXXXX")
keychain="$private_dir/build.keychain-db"
cleanup() {
  rm -f "$private_dir/signing.p12"
  if [[ -f "$keychain" ]]; then
    security delete-keychain "$keychain"
    printf '%s\n' "$original_keychains" | xargs security list-keychains -d user -s
  fi
  rm -rf "$private_dir"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

printf '%s' "$MACOS_CERTIFICATE_BASE64" | base64 -d > "$private_dir/signing.p12"
unset MACOS_CERTIFICATE_BASE64

password=$(openssl rand -hex 32)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 10800 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$private_dir/signing.p12" -k "$keychain" -f pkcs12 -x \
  -P "$MACOS_CERTIFICATE_PASSWORD" -T /usr/bin/codesign >/dev/null
rm "$private_dir/signing.p12"
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$password" "$keychain" >/dev/null
unset password MACOS_CERTIFICATE_PASSWORD

# Use the same search list for identity lookup and codesign. A direct lookup
# in a keychain file can succeed while codesign cannot resolve the identity.
security list-keychains -d user -s "$keychain"
identity=$(security find-identity -v -p codesigning |
  awk -v team="($APPLE_TEAM_ID)\"" '/"Developer ID Application: / && $NF == team { print $2 }')
if [[ ! "$identity" =~ ^[A-Fa-f0-9]{40}$ ]]; then
  echo 'Expected one valid Developer ID Application identity for the configured team.' >&2
  exit 1
fi

profile=skyphone-notary
# Authentication diagnostics can contain the Apple ID.
if ! xcrun notarytool store-credentials "$profile" --keychain "$keychain" --validate \
    --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" \
    --password "$APPLE_APP_SPECIFIC_PASSWORD" >/dev/null 2>&1; then
  echo 'Could not validate and store Apple notarization credentials.' >&2
  exit 1
fi
unset APPLE_ID APPLE_APP_SPECIFIC_PASSWORD APPLE_TEAM_ID

export MACOS_SIGNING_IDENTITY="$identity" MACOS_SIGNING_KEYCHAIN="$keychain" MACOS_NOTARY_PROFILE="$profile"
# Installed apps and their tickets must be readable by other local Mac users.
umask 022
python3 -B scripts/release/macos_notarize.py "$1"
