#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR=$PWD/target/ci-benchmark
export CARGO_PROFILE_DEV_DEBUG=0
logs=$CARGO_TARGET_DIR/logs
mkdir -p "$logs"
TIMEFORMAT=%R

measure() {
  local name=$1 seconds
  shift
  if ! seconds=$({ time "$@" >"$logs/$name.log" 2>&1; } 2>&1); then
    tail -20 "$logs/$name.log" >&2
    echo "$name failed, see $logs/$name.log" >&2
    exit 1
  fi
  printf '%-24s %8ss\n' "$name" "$seconds"
}

forget_ui() {
  cargo clean --quiet "$@" -p onlycode -p ui
}

release_cold() {
  rm -rf "$CARGO_TARGET_DIR/release"
  measure release-cold cargo build --release --locked -p onlycode
}

release_cached() {
  cargo build --quiet --release --locked -p onlycode
  forget_ui --release
  measure release-cached cargo build --release --locked -p onlycode
}

check() {
  scripts/check.sh >"$logs/check-warm-up.log" 2>&1
  forget_ui
  forget_ui --target-dir "$CARGO_TARGET_DIR/llvm-cov-target"
  measure check scripts/check.sh
}

mutants() {
  local output=$CARGO_TARGET_DIR/mutants
  mkdir -p "$output"
  measure mutants-sample sample_mutants "$output"
  tail -1 "$logs/mutants-sample.log"
}

sample_mutants() {
  local status=0
  cargo mutants --shard "${MUTANTS_SHARD:-0/200}" --sharding round-robin --no-shuffle --output "$1" || status=$?
  [[ $status == 0 || $status == 2 || $status == 3 ]]
}

for scenario in "${@:-check}"; do
  case $scenario in
    release-cold) release_cold ;;
    release-cached) release_cached ;;
    check) check ;;
    mutants) mutants ;;
    *)
      echo "Usage: $0 [release-cold|release-cached|check|mutants]..." >&2
      exit 2
      ;;
  esac
done
