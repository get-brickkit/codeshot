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
