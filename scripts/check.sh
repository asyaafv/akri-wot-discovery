#!/usr/bin/env bash
# Format, lint and test. Pass a name to run only matching tests, e.g.  check.sh td
# Never build a second copy of this project with the same build folder: tests can then run the wrong copy's code.
# The build folder lives inside Linux because Windows drives are slow from WSL.
export PATH=$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=$HOME/.cache/akri-wot-target
cd "$(dirname "$0")/.."
if [ $# -gt 0 ]; then exec cargo test -q --lib "$@"; fi
set -e; cargo fmt --check; cargo clippy -q --all-targets -- -D warnings; cargo test -q
