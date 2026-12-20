#!/bin/sh
# Odtwarza pliki pochodne ikony z assets/icon.icns (macOS: iconutil, sips, python3).
# Wynik: assets/icon-256.png (ikona okien) i assets/icon.ico (Windows: 16, 32, 48, 256 px).
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
iconutil -c iconset icon.icns -o "$tmp/icon.iconset"
set_dir="$tmp/icon.iconset"
cp "$set_dir/icon_256x256.png" icon-256.png
sips -z 48 48 "$set_dir/icon_32x32@2x.png" --out "$tmp/48.png" >/dev/null
python3 -I - "$set_dir/icon_16x16.png" "$set_dir/icon_32x32.png" "$tmp/48.png" "$set_dir/icon_256x256.png" icon.ico <<'PY'
import struct, sys
*sources, out = sys.argv[1:]
images = [open(p, 'rb').read() for p in sources]
entries, offset = b'', 6 + 16 * len(images)
for data in images:
    w, h = struct.unpack('>II', data[16:24])
    entries += struct.pack('<BBBBHHII', w % 256, h % 256, 0, 0, 1, 32, len(data), offset)
    offset += len(data)
open(out, 'wb').write(struct.pack('<HHH', 0, 1, len(images)) + entries + b''.join(images))
PY
echo "icon-256.png, icon.ico"
