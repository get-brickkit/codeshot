#!/bin/sh
# Writes what the real binary prints to web/content/, which the docs page turns into its option, theme and font tables.
# Run it after a change to the flags or the themes, then commit the files.
set -e
cd "$(dirname "$0")/../.."
cargo build --release
./target/release/plaq --help > web/content/cli-help.txt
./target/release/plaq --themes > web/content/cli-themes.txt
./target/release/plaq --fonts > web/content/cli-fonts.txt
