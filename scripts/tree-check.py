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

Two modes:

    --strict   only what we have: every folder of ours is where Linux keeps it,
               and inside a folder of ours the folder names are names Linux
               uses at that level. A folder that is ours by design (user/,
               .github/, .cargo/, and the arch/x86_64 subtree, which the porting
               document explains) is allowed and reported as OURS. This is the
               gate: it exits 1 when something is in the wrong place, so a
               commit is caught before it is pushed.
    --gap      the whole Linux tree against ours, as a list of what is missing.
               Information only; it always exits 0.

Usage: tree-check.py [--strict | --gap] [--linux PATH | --listing FILE] [--repo PATH]
Exit: 0 when the comparison ran, 1 when --strict found something in the wrong
place, 2 when the Linux side is not there.
"""

import argparse
import os
import sys

SKIP = {".git", "target", "artifacts", "node_modules", "__pycache__"}

# Folders that are ours and have no place in Linux's tree: the test programs
# (Linux has no user/), the repository's own machinery, and the arch/x86_64
# subtree, which this kernel keeps apart where Linux has arch/x86.
OURS = {"user", ".github", ".cargo", "arch/x86_64"}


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


def is_ours(path):
    """Whether a path is one we keep on purpose where Linux has none."""
    if path in OURS:
        return True
    return any(path == allowed or path.startswith(allowed + "/") for allowed in OURS)


def strict(mine, linux):
    """Every folder of ours where Linux keeps it, and its children by Linux's names."""
    wrong = []
    match = 0
    ours = 0
    for path in sorted(mine):
        if path in linux:
            match += 1
            continue
        if is_ours(path):
            ours += 1
            continue
        wrong.append(path)

    # Inside a folder of ours that Linux has, the folder names have to be names
    # Linux uses at that level: a folder in the wrong place is caught here even
    # when its own path is new.
    for path in sorted(mine):
        if path not in linux or is_ours(path):
            continue
        for child in sorted(mine):
            if not child.startswith(path + "/") or child.count("/") != path.count("/") + 1:
                continue
            if child not in linux and not is_ours(child):
                wrong.append(child)

    for path in sorted(set(wrong)):
        places = sorted(
            (p for p in linux if os.path.basename(p) == os.path.basename(path)),
            key=lambda p: (p.count("/"), p),
        )
        note = f"  (Linux: {places[0]})" if places else "  (Linux has no such folder)"
        print(f"WRONG PLACE  {path}{note}")
    print()
    print(f"match {match}  ours by design {ours}  wrong place {len(set(wrong))}")
    return 1 if wrong else 0


def gap(mine, linux):
    """The whole Linux tree against ours: what Linux has that we do not."""
    by_name = {}
    for path in linux:
        by_name.setdefault(os.path.basename(path), []).append(path)

    match = wrong = extra = missing = 0
    for path in sorted(mine):
        if path in linux:
            match += 1
            continue
        if is_ours(path):
            continue
        # The place Linux gives a name: the shallowest path with that name, so a
        # top-level folder is not reported against a documentation page that
        # happens to share its name.
        places = sorted(
            by_name.get(os.path.basename(path), []), key=lambda p: (p.count("/"), p)
        )
        if places:
            wrong += 1
            print(f"WRONG PLACE  {path}  (Linux: {places[0]})")
        else:
            extra += 1
            print(f"EXTRA        {path}")

    top = sorted(p for p in linux if "/" not in p and not p.startswith("."))
    for path in top:
        if path not in mine:
            missing += 1
            print(f"MISSING      {path}")
    for path in sorted(
        p for p in linux if p.count("/") == 1 and not p.startswith(".")
    ):
        parent = path.split("/")[0]
        if parent in mine and path not in mine:
            missing += 1
            print(f"MISSING      {path}")

    print()
    print(f"match {match}  missing {missing}  wrong place {wrong}  extra {extra}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--linux", default=os.environ.get("LINUX_TREE"))
    parser.add_argument("--listing")
    parser.add_argument("--strict", action="store_true")
    parser.add_argument("--gap", action="store_true")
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
    # What was compared against, and how much of it: an extracted tree that is
    # only part of the tarball shows up here as a small number, not as a wrong
    # answer.
    source = args.listing or args.linux or "/workspace/linux-ref/linux-7.3.10"
    print(f"# {source}: {len(linux)} folders, {len(mine)} of ours")
    if args.strict:
        return strict(mine, linux)
    return gap(mine, linux)


if __name__ == "__main__":
    sys.exit(main())
