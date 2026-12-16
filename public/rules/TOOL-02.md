# TOOL-02 Run Clippy on every change and fail on warnings

Level: Must
Checked by: `cargo clippy --all-targets --all-features -- -D warnings`

Most of the rules in this guide have a lint behind them. Set the lints in `Cargo.toml`, where everyone gets them, and deny warnings only in CI, so a new compiler doesn't break someone's local build. The Setup page has a complete file.

Prefer:

```toml
[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
undocumented_unsafe_blocks = "warn"
unwrap_used = "warn"
```

- `priority = -1`: Lets the single lints below override the group

See also:
- AI-02 Give the agent the checks, not only the rules

Sources:
- ANSSI DENV-LINTER: [Use linter regularly](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-LINTER)
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)
- NIST PW.7.2: [Review or analyse the code, and record the issues found](https://csrc.nist.gov/pubs/sp/800/218/final)
