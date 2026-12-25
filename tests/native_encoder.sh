#!/bin/bash
# Run on a Mac with Xcode Command Line Tools and a hardware H.264 encoder.
set -euo pipefail
cd "$(dirname "$0")/.."
temp_dir=$(mktemp -d)
trap 'rm -rf "$temp_dir"' EXIT

xcrun clang -Wall -Wextra -Werror -O2 -fobjc-arc -mmacosx-version-min=11.0 \
    -Isrc/ios/native tests/native_encoder.m src/ios/native/encoder.m \
    -framework Foundation -framework CoreVideo -framework CoreMedia -framework VideoToolbox \
    -o "$temp_dir/encoder_test"

python3 - "$temp_dir/encoder_test" <<'PY'
import struct
import subprocess
import sys

data = subprocess.check_output([sys.argv[1]])
offset = 0
keyframes = []
start = b"\0\0\0\1"
for i in range(40):
    w, h, key, length = struct.unpack_from(">4I", data, offset)
    assert (w, h) == ((480, 1056) if i < 36 else (1056, 480)), (i, w, h)
    offset += 16
    frame = data[offset:offset + length]
    offset += length
    assert len(frame) == length and frame.startswith(start), i
    nals = [nal[0] & 31 for nal in frame[4:].split(start)]
    assert key == (5 in nals), (i, key, nals)
    if key:
        assert nals[:2] == [7, 8], (i, nals)
        keyframes.append(i)
    else:
        assert 1 in nals, (i, nals)

assert offset == len(data)
assert {0, 3, 36}.issubset(keyframes), keyframes
assert max(b - a for a, b in zip(keyframes, keyframes[1:])) <= 30, keyframes
print(f"Encoded 40 frames, including rotation and forced IDR. Keyframes: {keyframes}")
PY
