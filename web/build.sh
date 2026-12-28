#!/bin/sh
# Builds the module so that everybody gets the same bytes, wherever the files lie.
set -eu
cd "$(dirname "$0")/.."
cargo="${CARGO_HOME:-$HOME/.cargo}"
# The version comes from rust-toolchain or the call; 1.99.1 made the published bytes.
RUSTFLAGS="--remap-path-prefix=$PWD=/goreemark --remap-path-prefix=$cargo=/cargo --remap-path-prefix=$(rustc +1.99.1 --print sysroot 2>/dev/null || rustc --print sysroot)=/rust" \
	cargo ${GOREEMARK_TOOLCHAIN:-+1.99.1} build --locked --profile web -p goreemark-web --target wasm32-unknown-unknown
sha256sum "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web/goreemark_web.wasm"
