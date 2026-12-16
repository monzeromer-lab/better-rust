# Toolchain and lints

Let machines catch what machines can, so that reviewers can read for meaning.

## TOOL-01 Build releases with a pinned stable toolchain

Level: Must

Nightly features change or vanish without notice. Pin the version in `rust-toolchain.toml` so that every machine and CI run uses the same compiler, and update it on purpose. Tools that need nightly, such as Miri, can run next to it with `cargo +nightly`.

Prefer:

```toml
# rust-toolchain.toml
[toolchain]
channel = "1.100.0"
components = ["clippy", "rustfmt"]
```

- `"1.100.0"`: The exact version, so everyone builds with the same compiler

See also:
- DEP-01 Commit `Cargo.lock`

Sources:
- ANSSI DENV-STABLE: [Use a stable compilation toolchain](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-STABLE)
- Google: [No unstable features](https://google.github.io/styleguide/rustguide.html#no-unstable-features)
- NIST PW.6.1: [Use compiler and build tools that improve security](https://csrc.nist.gov/pubs/sp/800/218/final)

## TOOL-02 Run Clippy on every change and fail on warnings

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

## TOOL-03 Format with `rustfmt` and stop discussing it

Level: Should
Checked by: `cargo fmt --check`

Formatted code gives smaller diffs and shorter reviews. Stay close to the defaults. Save `#[rustfmt::skip]` for tables and matrices that are aligned by hand.

Where sources differ: Google sets `max_width = 100`, which is also rustfmt's default. The Linux kernel uses the defaults unchanged.

Sources:
- ANSSI DENV-FORMAT: [Use Rust formatter (rustfmt)](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-FORMAT)
- Google: [Use the appropriate formatting tool](https://google.github.io/styleguide/rustguide.html#use-the-appropriate-formatting-tool)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)

## TOOL-04 Silence a lint with `#[expect]` and a reason

Level: Should
Checked by: `clippy::allow_attributes`, `clippy::allow_attributes_without_reason`

`#[allow]` stays behind long after the problem has gone. `#[expect]` warns when the lint no longer fires, so it removes itself from your code.

Avoid:

```rust
#[allow(clippy::too_many_arguments)]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```

- `#[allow(`: Stays here long after the reason has gone

Prefer:

```rust
#[expect(clippy::too_many_arguments, reason = "mirrors the C function it wraps")]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```

- `#[expect(`: Warns you once it's no longer needed
- `reason =`: Saves the next reader from guessing

Exceptions: Keep `#[allow]` for macros and for code that only some targets compile, where the lint doesn't always fire.

Sources:
- Microsoft M-LINT-OVERRIDE-EXPECT: [Lint overrides should use `#[expect]`](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LINT-OVERRIDE-EXPECT)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)

## TOOL-05 Keep build settings in files, not in the environment

Level: Should

A `RUSTFLAGS` set in someone's shell gives a build that nobody else can reproduce. Keep `RUSTC`, `RUSTC_WRAPPER` and `RUSTFLAGS` unset, and put options in `Cargo.toml` or `.cargo/config.toml`, where they're reviewed.

Where sources differ: ANSSI requires these variables to be left alone. Compiler caches such as `sccache` work by setting `RUSTC_WRAPPER`, so a strict reading rules them out. Don't use one for the builds you release.

Sources:
- ANSSI DENV-CARGO-ENVVARS: [Keep default values for compiler environment variables when running cargo](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-ENVVARS)
- NIST PW.6.2: [Decide which compiler and build features to use, and how](https://csrc.nist.gov/pubs/sp/800/218/final)

## TOOL-06 Read automatic fixes before you commit them

Level: Must

`cargo fix` and `cargo clippy --fix` can change what a program does, and so can an AI agent. Run them on a clean working tree, read the diff, and run the tests.

Prefer:

```bash
git diff --quiet && cargo clippy --fix
git diff
cargo test
```

- `git diff --quiet`: Stops if you have unstaged edits, so the diff shows only the fixes

See also:
- AI-03 Review generated code as if a stranger sent it

Sources:
- ANSSI DENV-AUTOFIX: [Manually check automatic fixes](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-AUTOFIX)
- Microsoft M-DESIGN-FOR-AI: [Design with AI use in mind](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-DESIGN-FOR-AI)

## TOOL-07 Start new crates on the latest edition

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

