#!/usr/bin/env bash
# ci/check.sh: run this locally, in CI, and from your agent.
set -euo pipefail

cargo fmt --check                                                   # TOOL-03
cargo clippy --locked --all-targets --all-features -- -D warnings   # TOOL-02
cargo test --locked --all-features
cargo deny check                                                    # DEP-02
