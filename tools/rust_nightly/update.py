#!/usr/bin/env python3
# Pins a Rust nightly: writes nix/rust-nightly.json from the channel manifest of
# the given date, for the hosts below and every arch whose toolchain is nightly
# and whose target is not its own.

import json
import subprocess
import sys
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HOSTS = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]
HOST_COMPONENTS = ["rustc", "cargo", "rust-std", "rustfmt-preview", "clippy-preview", "rust-analyzer-preview"]


def arch_targets():
    # Without the paths of target specs, which nix would copy to its store for JSON.
    apply = "p: map (a: { inherit (a) triple toolchain; custom = a ? target_spec; }) (builtins.attrValues p.archs)"
    archs = json.loads(subprocess.run(
        ["nix", "eval", "--json", "--file", str(ROOT / "nix" / "platforms.nix"), "--apply", apply],
        capture_output=True, text=True, check=True).stdout)
    targets = []
    for arch in archs:
        if arch["toolchain"] == "nightly" and not arch["custom"] and arch["triple"] not in targets:
            targets.append(arch["triple"])
    return targets


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: update.py <YYYY-MM-DD>")
    date = sys.argv[1]
    url = f"https://static.rust-lang.org/dist/{date}/channel-rust-nightly.toml"
    with urllib.request.urlopen(url) as response:
        manifest = tomllib.loads(response.read().decode())

    wanted = [(c, h) for c in HOST_COMPONENTS for h in HOSTS]
    wanted += [("rust-std", t) for t in arch_targets()]
    wanted.append(("rust-src", "*"))

    pkg = {}
    for component, target in wanted:
        entry = manifest["pkg"][component]["target"].get(target)
        if not entry or not entry.get("available"):
            sys.exit(f"{component} for {target} is not in the {date} nightly")
        pkg.setdefault(component, {})[target] = {"url": entry["xz_url"], "hash": entry["xz_hash"]}

    out = ROOT / "nix" / "rust-nightly.json"
    out.write_text(json.dumps({"date": date, "pkg": pkg}, indent=2, sort_keys=True) + "\n")
    print(f"wrote {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
