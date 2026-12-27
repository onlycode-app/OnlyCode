# 0003: Keep CI fast

- Status: Accepted
- Date: 2026-12-22

## Context

AI agents write code quickly, so waiting for CI can become the slowest part of development. Standard GitHub runners are free for a public repository, but macOS runners are scarce, and jobs can wait more than ten minutes to start.

We also have our own Linux runner, `onlycode-linux`, where the dependencies of `main` are already compiled.

## Decision

Pull requests only run checks that are fast and useful. Slow checks run every night.

| When | Checks | Runner |
|---|---|---|
| Pull request and `main` | Format, `cargo-machete`, `cargo-deny` | Linux |
| Pull request from this repository, and `main` | Clippy, tests with coverage | `onlycode-linux` |
| Pull request from a fork | Clippy, tests with coverage | macOS |
| Push to `main`, or by hand | Release builds, kept as artifacts | macOS, Windows, Linux |
| Push of a `v*` tag | The release builds of the same commit on `main`, attached to a draft GitHub release | Linux |
| Every night, or by hand | Clippy, tests with coverage | macOS |
| Every night, or by hand | Mutation tests | `onlycode-linux` |

- `onlycode-linux` refuses pull requests from forks, because they could run any code on our machine.
- CI on `onlycode-linux` must use the same build options as its compiled dependencies, or everything is compiled again.

- A tag builds again, without a cache, only when `main` has no finished build of the same commit from the last 14 days.
- The icons are packed into one file when `icons` is built. Reading thousands of files in each test, or compiling an entry with code for each of them, took most of the time of the checks.
- Clippy and the tests run at the same time.
- The mutation tests run in one job. Split between four, they took every `onlycode-linux` runner and blocked the other checks.
- `scripts/ci-benchmark.sh` measures the slow parts of CI on our own machines.

## Consequences

- Releases trust the builds of `main`, which use a dependency cache.
- An error that only happens on macOS, or a weak test, can be found up to a day after the merge.
- When `onlycode-linux` is offline, pull requests from this repository wait for it.
- Windows is only built, after the merge. No tests run on it.
