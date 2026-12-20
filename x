#!/usr/bin/env bash
# Build, run and check ZangOS. Every claim the README makes is a command here.
set -euo pipefail
cd "$(dirname "$0")"

TARGET_DIR="target/x86_64-unknown-none/release"
KERNEL="$TARGET_DIR/zangos-kernel"
IMAGE="zangos.img"

build() {
    cargo build --release --target x86_64-unknown-none
}

image() {
    build
    python3 scripts/mkimage.py "$KERNEL" "$IMAGE"
}

case "${1:-build}" in
    build)
        build
        ;;
    image)
        image
        ;;
    run)
        image
        exec qemu-system-x86_64 -m 128M -drive "format=raw,file=$IMAGE,if=ide" -serial stdio
        ;;
    test)
        image
        python3 scripts/boot-test.py "$IMAGE" artifacts
        ;;
    fmt)
        if [ "${2:-}" = "--check" ]; then
            cargo fmt --all -- --check
        else
            cargo fmt --all
        fi
        ;;
    clippy)
        cargo clippy --release --target x86_64-unknown-none -- -D warnings
        ;;
    clean)
        cargo clean
        rm -f "$IMAGE"
        rm -rf artifacts
        ;;
    *)
        echo "usage: ./x {build|image|run|test|fmt [--check]|clippy|clean}" >&2
        exit 2
        ;;
esac
