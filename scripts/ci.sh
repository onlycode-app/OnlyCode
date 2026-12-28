#!/usr/bin/env sh
set -eu

echo "Running cargo fmt"
cargo fmt

echo "Checking that Rust files have at most 200 lines"
find crates -name '*.rs' -exec awk 'FNR == 201 { print FILENAME " exceeds 200 lines"; failed = 1 } END { exit failed }' {} +

echo "Running cargo clippy"
cargo clippy --all-targets --all-features -- -D warnings

echo "Running cargo llvm-cov"
cargo llvm-cov --all-targets --all-features --show-missing-lines

echo "Running cargo build"
cargo build --locked
