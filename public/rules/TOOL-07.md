# TOOL-07 Start new crates on the latest edition

Level: Should

The 2024 edition requires `unsafe extern` and `#[unsafe(no_mangle)]`, and it warns about unsafe operations inside an `unsafe fn` that have no block of their own. Declare the oldest compiler you support with `rust-version`, and test against it.

Prefer:

```toml
[package]
name = "parser"
edition = "2024"
rust-version = "1.90"
```

- `edition = "2024"`: What cargo new picks for you
- `rust-version = "1.90"`: An older compiler gives a clear error instead of a strange one

Where sources differ: ANSSI recommends no particular edition, as long as you follow the rules for the one you choose.

Sources:
- Microsoft M-LATEST-EDITION: [New crates target latest edition](https://microsoft.github.io/rust-guidelines/guidelines/project/index.html#M-LATEST-EDITION)
- Microsoft M-MSRV: [MSRV is conservatively updated](https://microsoft.github.io/rust-guidelines/guidelines/project/index.html#M-MSRV)
