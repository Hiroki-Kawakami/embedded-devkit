#!/bin/sh
# Runs all of the crate's tests, with pictures that other encoders write. Run
# inside the nix dev shell, from anywhere.
set -e

DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT

nix-shell -p libjpeg pkg-config libwebp ffmpeg-headless \
    'python3.withPackages (ps: [ ps.pillow ])' --run "
    set -e
    cd '$OUT'
    python3 '$DIR/gen_fixtures.py' '$OUT'
    python3 '$DIR/gen_pillow_fixtures.py' '$OUT'
    python3 '$DIR/gen_webp_fixtures.py' '$OUT'
    cc '$DIR/gen_jpeg.c' \$(pkg-config --cflags --libs libjpeg) -o gen_jpeg
    ./gen_jpeg
"

cd "$DIR/../../../.."
DEVKIT_TEST_FIXTURES=$OUT devkit test devkit_image -- --include-ignored
