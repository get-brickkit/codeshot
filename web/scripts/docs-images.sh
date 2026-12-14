#!/bin/sh
# Renders the docs' example images with the real CLI into web/public/docs/. Not part of `bun run build`:
# run it when the look of the output changes, then commit the PNGs.
set -e
cd "$(dirname "$0")/../.."
cargo build --release
plaq=./target/release/plaq
out=web/public/docs
src=web/scripts/docs-samples
mkdir -p "$out/thread"
$plaq $src/orders.ts -o $out/quick-start.png
$plaq $src/orders.ts --theme brick --light -p 32 -o $out/light.png
$plaq $src/orders.ts --theme vercel --no-bg -p 16 -o $out/transparent.png
$plaq $src/orders.ts --theme candy -n --highlight 6-7 -o $out/highlight.png
$plaq $src/orders.ts --theme $src/mine.json -o $out/own-theme.png
$plaq --md $src/thread.md -o $out/thread/
$plaq $src/orders.ts --theme $src/look-example.json -o $out/look-example.png
# The social card: a code window that reads plaq, cropped to 1200 by 630.
$plaq $src/og.sh -l bash -t plaq -p 128 --scale 3 -o $out/og-raw.png
python3 - "$out" <<'PY'
import sys
from PIL import Image
out = sys.argv[1]
im = Image.open(f"{out}/og-raw.png").convert("RGB")
k = max(1200 / im.width, 630 / im.height)
im = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)
x, y = (im.width - 1200) // 2, (im.height - 630) // 2
im.crop((x, y, x + 1200, y + 630)).save(f"{out}/../og.png", optimize=True)
PY
rm web/public/docs/og-raw.png
