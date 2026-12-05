#!/usr/bin/env python3
"""Verify that every pinned apt version in build/pkgs/*-apt.txt still exists.

The Docker image installs exact versions (pkg=version) from Debian bookworm.
Debian drops superseded point-release versions from the mirrors, so a pin that
built last week can fail with "Version ... was not found" on the next release.

Usage: check-apt-pins.py [--fix] [files...]
  (default)  exit 1 and list stale pins
  --fix      rewrite stale pins to the newest available version
"""
import lzma
import pathlib
import re
import subprocess
import sys
import urllib.request

SUITES = [
    ("https://deb.debian.org/debian", "bookworm"),
    ("https://deb.debian.org/debian", "bookworm-updates"),
    ("https://security.debian.org/debian-security", "bookworm-security"),
]
ARCHES = ["amd64", "arm64"]  # the image is published for both


def load_index(arch):
    avail = {}
    for base, suite in SUITES:
        url = f"{base}/dists/{suite}/main/binary-{arch}/Packages.xz"
        data = lzma.decompress(urllib.request.urlopen(url, timeout=60).read()).decode()
        for blk in data.split("\n\n"):
            name = re.search(r"^Package: (.+)$", blk, re.M)
            ver = re.search(r"^Version: (.+)$", blk, re.M)
            if name and ver:
                avail.setdefault(name.group(1), set()).add(ver.group(1))
    return avail


def newest(versions):
    best = None
    for v in versions:
        if best is None or subprocess.run(["dpkg", "--compare-versions", v, "gt", best]).returncode == 0:
            best = v
    return best


def main():
    args = sys.argv[1:]
    fix = "--fix" in args
    files = [pathlib.Path(a) for a in args if not a.startswith("--")]
    if not files:
        files = sorted(pathlib.Path(__file__).parent.glob("pkgs/*-apt.txt"))
    indexes = {arch: load_index(arch) for arch in ARCHES}
    stale = 0
    for f in files:
        out = []
        for line in f.read_text().split("\n"):
            if not line.strip() or line.lstrip().startswith("#") or "=" not in line:
                out.append(line)
                continue
            pkg, ver = line.split("=", 1)
            replacement = ver
            for arch, avail in indexes.items():
                versions = avail.get(pkg, set())
                if ver in versions:
                    continue
                # arch:all packages appear in every index; arch-specific ones may not exist on some arches
                if not versions:
                    print(f"{f}: {pkg} not found for {arch}", file=sys.stderr)
                    stale += 1
                    continue
                replacement = newest(versions)
                print(f"{f}: {pkg}={ver} is gone on {arch}; newest is {replacement}")
                stale += 1
            out.append(f"{pkg}={replacement}" if replacement != ver else line)
        if fix:
            f.write_text("\n".join(out))
    if stale and not fix:
        print(f"\n{stale} stale apt pin(s). Run: python3 build/check-apt-pins.py --fix", file=sys.stderr)
        return 1
    return 0


sys.exit(main())
