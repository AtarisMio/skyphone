#!/bin/sh
# Rebuild the small standalone DEX embedded by the Mac private input helper.
set -eu
cd "$(dirname "$0")"
sdk="${ANDROID_HOME:?Set ANDROID_HOME to the Android SDK}"
jar="$sdk/platforms/android-34/android.jar"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
javac --release 11 -g:none -classpath "$jar" -d "$tmp" ReleaseFocus.java
"$sdk/build-tools/34.0.0/d8" --release --min-api 29 --lib "$jar" --output "$tmp" "$tmp/skyphone/ReleaseFocus.class"
cp "$tmp/classes.dex" ReleaseFocus.dex
