#!/usr/bin/env python3
"""Puts a static busybox in target/ for the disk image.

The kernel runs a real Linux binary, so the test program is a real busybox:
statically linked against musl, so it needs nothing from this system but the
system calls it makes. The download is pinned and checked against its hash, so
a changed file upstream fails the build instead of quietly changing the test.
"""

import hashlib
import os
import sys
import urllib.request

URL = "https://busybox.net/downloads/binaries/1.35.0-x86_64-linux-musl/busybox"
SHA256 = "6e123e7f3202a8c1e9b1f94d8941580a25135382b99e8d3e34fb858bba311348"
DESTINATION = os.path.join("target", "busybox")


def main() -> int:
    if os.path.exists(DESTINATION):
        with open(DESTINATION, "rb") as handle:
            if hashlib.sha256(handle.read()).hexdigest() == SHA256:
                print(f"busybox: already here, {os.path.getsize(DESTINATION)} bytes")
                return 0
    os.makedirs(os.path.dirname(DESTINATION), exist_ok=True)
    try:
        with urllib.request.urlopen(URL, timeout=60) as response:
            data = response.read()
    except Exception as error:  # the build fails with the reason
        print(f"busybox: could not download {URL}: {error}", file=sys.stderr)
        return 1
    digest = hashlib.sha256(data).hexdigest()
    if digest != SHA256:
        print(f"busybox: {URL} is {digest}, not {SHA256}", file=sys.stderr)
        return 1
    with open(DESTINATION, "wb") as handle:
        handle.write(data)
    print(f"busybox: {len(data)} bytes from {URL}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
