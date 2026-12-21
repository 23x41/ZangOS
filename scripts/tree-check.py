#!/usr/bin/env python3
"""Compare this repository's tree with the Linux 7.3.10 tree.

Linux is the shape this kernel is laid out in, at the top level and inside the
folders where we have code. This prints what matches, what Linux has that we do
not, what we keep in a different place than Linux does, and what is ours alone.

Every line starts with one of:

    MATCH        the same path is in both trees
    MISSING      Linux has this path and we do not
    WRONG PLACE  we have this path, and Linux keeps that name elsewhere
    EXTRA        we have this path, and Linux has no such name anywhere

The comparison is of folders: this is about where code sits, and our files are
Rust where Linux's are C, so comparing file names would say nothing. MATCH is by
path. WRONG PLACE and EXTRA are by folder name, so a folder that moved shows up
with the place Linux gives it. MISSING is reported for the top level and one
level inside the folders we have, which is as far as a comparison stays useful
while most of Linux is not here yet.

The Linux side is either an extracted tree (--linux, default
$LINUX_TREE or /workspace/linux-ref/linux-7.3.10) or a listing of one, the
output of `tar -t` for the tarball (--listing). Without either, this exits 2 and
compares nothing: it never guesses.

Usage: tree-check.py [--linux PATH | --listing FILE] [--repo PATH]
Exit: 0 when the comparison ran, 2 when the Linux side is not there.
"""

import argparse
import os
import sys

SKIP = {".git", "target", "artifacts", "node_modules", "__pycache__"}


def linux_from_tree(root):
    """Every folder under an extracted Linux tree, relative to it."""
    paths = set()
    for directory, folders, _ in os.walk(root):
        folders[:] = [f for f in folders if f not in SKIP]
        for name in folders:
            paths.add(os.path.relpath(os.path.join(directory, name), root))
    return paths


def linux_from_listing(path):
    """Every folder in a `tar -t` listing of the Linux tarball.

    A listing marks a folder with a trailing slash, and a symlink to a folder
    with none, so only the entries written as folders are taken.
    """
    paths = set()
    with open(path, "r", errors="replace") as handle:
        for line in handle:
            line = line.strip()
            if not line.endswith("/"):
                continue
            parts = line.rstrip("/").split("/")
            if len(parts) > 1 and parts[0].startswith("linux-"):
                parts = parts[1:]
            line = "/".join(parts)
            if line and line not in SKIP:
                paths.add(line)
    return paths


def ours(root):
    """Every folder of ours, relative to the repository root."""
    paths = set()
    for directory, folders, _ in os.walk(root):
        folders[:] = [f for f in folders if f not in SKIP]
        for name in folders:
            paths.add(os.path.relpath(os.path.join(directory, name), root))
    return paths


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--linux", default=os.environ.get("LINUX_TREE"))
    parser.add_argument("--listing")
    parser.add_argument("--repo", default=os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    args = parser.parse_args()

    if args.listing:
        if not os.path.exists(args.listing):
            print(f"tree-check: no listing at {args.listing}", file=sys.stderr)
            return 2
        linux = linux_from_listing(args.listing)
    else:
        root = args.linux or "/workspace/linux-ref/linux-7.3.10"
        if not os.path.isdir(root):
            print(
                f"tree-check: no Linux tree at {root}. Pass --linux PATH, or a "
                f"`tar -t` listing of the tarball with --listing FILE.",
                file=sys.stderr,
            )
            return 2
        linux = linux_from_tree(root)

    mine = ours(args.repo)
    by_name = {}
    for path in linux:
        by_name.setdefault(os.path.basename(path), []).append(path)

    match = wrong = extra = missing = 0
    report = []
    for path in sorted(mine):
        if path in linux:
            match += 1
            report.append(("MATCH", path, ""))
            continue
        # The place Linux gives a name: the shallowest path with that name, so a
        # top-level folder is not reported against a documentation page that
        # happens to share its name.
        places = sorted(
            by_name.get(os.path.basename(path), []), key=lambda p: (p.count("/"), p)
        )
        if places:
            wrong += 1
            report.append(("WRONG PLACE", path, places[0]))
        else:
            extra += 1
            report.append(("EXTRA", path, ""))

    # The gap: the top level, and one level inside the folders we have.
    top = sorted(p for p in linux if "/" not in p and not p.startswith("."))
    for path in top:
        if path not in mine:
            missing += 1
            report.append(("MISSING", path, ""))
    for path in sorted(
        p for p in linux if p.count("/") == 1 and not p.startswith(".")
    ):
        parent = path.split("/")[0]
        if parent in mine and path not in mine:
            missing += 1
            report.append(("MISSING", path, ""))

    for kind, path, note in report:
        if note:
            print(f"{kind:12} {path}  (Linux: {note})")
        else:
            print(f"{kind:12} {path}")
    print()
    print(f"match {match}  missing {missing}  wrong place {wrong}  extra {extra}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
