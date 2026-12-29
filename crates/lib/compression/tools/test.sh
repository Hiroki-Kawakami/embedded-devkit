#!/bin/sh
# Runs all of the crate's tests, with streams that Pillow writes. Run inside the
# nix dev shell, from anywhere.
set -e

DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
OUT=$(mktemp -d)
trap 'rm -rf "$OUT"' EXIT

nix-shell -p 'python3.withPackages (ps: [ ps.pillow ])' \
    --run "python3 '$DIR/gen_fixtures.py' '$OUT'"

cd "$DIR/../../../.."
DEVKIT_TEST_FIXTURES=$OUT devkit test devkit_compression -- --include-ignored
