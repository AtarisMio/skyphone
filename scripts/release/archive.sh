#!/usr/bin/env bash
set -euo pipefail
# Suppress macOS AppleDouble metadata without excluding real files by name.
COPYFILE_DISABLE=1 tar -czf "$1" -C "$2" "${@:3}"
