## Rust

- Follow the rules in `docs/better-rust.md`. Each one has an id, such as ERR-02.
- Before you say a task is done, run `ci/check.sh` and make it pass.
- Don't add `unsafe`, a dependency, or `#[expect]` without saying so and why.
- Never `unwrap()` data from outside the process. `expect("reason")` is for
  invariants only.
- When you break a rule on purpose, name its id in a comment beside the code.
