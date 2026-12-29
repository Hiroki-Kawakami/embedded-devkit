#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 Hiroki Kawakami
#
# Makes the images of the tests with the file systems of macOS, the only system
# that it runs on: python3 crates/lib/fs/tools/gen_images.py
#
# An image has its number of blocks, then for each block that is not all zeros
# its number, a length and the bytes up to the last that is not 0.

import errno
import os
import plistlib
import shutil
import struct
import subprocess
import tempfile
from pathlib import Path

OUT = Path(__file__).parent.parent / "src/tests/images"
BLOCK = 512
MODIFIED = 1_700_000_000
INTERLEAVED = 45_000
APPLE_DOUBLE = b"\x00\x05\x16\x07"

IMAGES = {
    "fat12": (1440 * 1024, ["newfs_msdos", "-F", "12", "-c", "1", "-v", "TEST"]),
    "fat16": (8 << 20, ["newfs_msdos", "-F", "16", "-c", "1", "-v", "TEST"]),
    "fat32": (40 << 20, ["newfs_msdos", "-F", "32", "-c", "1", "-v", "TEST"]),
    "exfat": (8 << 20, ["newfs_exfat", "-b", "512", "-v", "TEST"]),
}


def pattern(seed, size):
    """Mostly zeros, for the images to be small, but no two blocks are the same."""
    out = bytearray(size)
    for start in range(0, size, BLOCK):
        block = start // BLOCK
        for i in range(min(16, size - start)):
            out[start + i] = (seed * 31 + block * 7 + (block >> 8) + i * 13) & 0xff
    return bytes(out)


def sync(file):
    file.flush()
    os.fsync(file.fileno())


def fill(root):
    (root / "hello.txt").write_bytes(b"Hello, file system\n")
    (root / "EMPTY.BIN").write_bytes(b"")
    (root / "A long name with spaces.txt").write_bytes(b"long\n")
    (root / "日本語のファイル.txt").write_bytes("こんにちは\n".encode())
    (root / "dir/Sub").mkdir(parents=True)
    (root / "dir/Sub/deep.bin").write_bytes(pattern(3, 5000))
    (root / "many").mkdir()
    for i in range(100):
        (root / f"many/file number {i:03}.txt").write_bytes(b"%d\n" % i)
    # Written in turns, so that neither is in one piece.
    with open(root / "first.bin", "wb") as first, open(root / "second.bin", "wb") as second:
        for start in range(0, INTERLEAVED, BLOCK):
            for seed, file in ((1, first), (2, second)):
                file.write(pattern(seed, INTERLEAVED)[start:start + BLOCK])
                sync(file)
    (root / "whole.bin").write_bytes(pattern(4, 40_000))
    with open(root / "hole.bin", "wb") as hole:
        hole.write(b"x" * 100)
        hole.truncate(10_000)
    for path in root.rglob("*"):
        if path.is_file() and not path.name.startswith("."):
            os.utime(path, (MODIFIED, MODIFIED))


def clean(root):
    """Removes what macOS adds, which tells of the computer, and overwrites it."""
    def remove_added():
        shutil.rmtree(root / ".fseventsd", ignore_errors=True)
        for path in [Path(folder) / name for folder, _, names in os.walk(root) for name in names]:
            path.with_name(f"._{path.name.removeprefix('._')}").unlink(missing_ok=True)

    remove_added()
    zeros = root / "zeros"
    with open(zeros, "wb", buffering=0) as file:
        try:
            while file.write(bytes(BLOCK)):
                pass
        except OSError as error:
            if error.errno != errno.ENOSPC:
                raise
        os.fsync(file.fileno())
    zeros.unlink()
    remove_added()


def run(*command):
    return subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout


def pack(image):
    out = bytearray(struct.pack("<I", len(image) // BLOCK))
    for start in range(0, len(image), BLOCK):
        block = image[start:start + BLOCK].rstrip(b"\0")
        # macOS adds a last file of its own as `zeros` is made.
        if block and not block.startswith(APPLE_DOUBLE):
            out += struct.pack("<IH", start // BLOCK, len(block)) + block
    return bytes(out)


def make(name, size, newfs, folder):
    image, root = folder / f"{name}.img", folder / name
    with open(image, "wb") as file:
        file.truncate(size)
    root.mkdir()
    attach = ["hdiutil", "attach", "-imagekey", "diskimage-class=CRawDiskImage", "-nomount", "-plist", str(image)]
    disk = plistlib.loads(run(*attach))["system-entities"][0]["dev-entry"]
    try:
        run(f"/sbin/{newfs[0]}", *newfs[1:], disk.replace("/dev/disk", "/dev/rdisk"))
        run("diskutil", "mount", "nobrowse", "-mountPoint", str(root), disk)
        try:
            fill(root)
            clean(root)
        finally:
            run("diskutil", "unmount", disk)
        run("/sbin/fsck_exfat" if name == "exfat" else "/sbin/fsck_msdos", "-n", disk)
    finally:
        run("hdiutil", "detach", disk)
    packed = pack(image.read_bytes())
    (OUT / f"{name}.bin").write_bytes(packed)
    print(f"{name}: {len(packed)} bytes")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as folder:
        for name, (size, newfs) in IMAGES.items():
            make(name, size, newfs, Path(folder))


main()
