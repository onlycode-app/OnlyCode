#!/usr/bin/env bash
set -uo pipefail

cd "$(dirname "$0")/.."
clippy_log=$(mktemp)
trap 'rm -f "$clippy_log"' EXIT

cargo clippy --locked --all-targets --all-features -- -D warnings >"$clippy_log" 2>&1 &
clippy=$!
cargo llvm-cov --locked --all-targets --all-features --show-missing-lines
tests_status=$?
wait "$clippy"
clippy_status=$?
cat "$clippy_log"
exit $((clippy_status || tests_status))
