# Toolchain and lints
slug: tooling
lead: Let machines catch what machines can, so that reviewers can read for meaning.
group: healthy

## TOOL-01 Build releases with a pinned stable toolchain
level: must
sources: anssi:DENV-STABLE, google:no-unstable-features, nist:PW.6.1

Nightly features change or vanish without notice. Pin the version in `rust-toolchain.toml` so that every machine and CI run uses the same compiler, and update it on purpose. Tools that need nightly, such as Miri, can run next to it with `cargo +nightly`.

### Prefer
```toml
# rust-toolchain.toml
[toolchain]
channel = "1.100.0"
components = ["clippy", "rustfmt"]
```
> `"1.100.0"` The exact version, so everyone builds with the same compiler

## TOOL-02 Run Clippy on every change and fail on warnings
level: must
enforce: cargo clippy --all-targets --all-features -- -D warnings
sources: anssi:DENV-LINTER, microsoft:M-STATIC-VERIFICATION, nist:PW.7.2
related: AI-02

Most of the rules in this guide have a lint behind them. Set the lints in `Cargo.toml`, where everyone gets them, and deny warnings only in CI, so a new compiler doesn't break someone's local build. The Setup page has a complete file.

### Prefer
```toml
[workspace.lints.clippy]
pedantic = { level = "warn", priority = -1 }
undocumented_unsafe_blocks = "warn"
unwrap_used = "warn"
```
> `priority = -1` Lets the single lints below override the group

## TOOL-03 Format with `rustfmt` and stop discussing it
level: should
enforce: cargo fmt --check
sources: anssi:DENV-FORMAT, google:use-the-appropriate-formatting-tool, linux:coding-guidelines, microsoft:M-STATIC-VERIFICATION

Formatted code gives smaller diffs and shorter reviews. Stay close to the defaults. Save `#[rustfmt::skip]` for tables and matrices that are aligned by hand.

### Differs
Google sets `max_width = 100`, which is also rustfmt's default. The Linux kernel uses the defaults unchanged.

## TOOL-04 Silence a lint with `#[expect]` and a reason
level: should
enforce: clippy::allow_attributes, clippy::allow_attributes_without_reason
sources: microsoft:M-LINT-OVERRIDE-EXPECT, linux:coding-guidelines

`#[allow]` stays behind long after the problem has gone. `#[expect]` warns when the lint no longer fires, so it removes itself from your code.

### Avoid
```rust
#[allow(clippy::too_many_arguments)]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```
> `#[allow(` Stays here long after the reason has gone

### Prefer
```rust
#[expect(clippy::too_many_arguments, reason = "mirrors the C function it wraps")]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```
> `#[expect(` Warns you once it's no longer needed
> `reason =` Saves the next reader from guessing

### Except
Keep `#[allow]` for macros and for code that only some targets compile, where the lint doesn't always fire.

## TOOL-05 Keep build settings in files, not in the environment
level: should
sources: anssi:DENV-CARGO-ENVVARS, nist:PW.6.2

A `RUSTFLAGS` set in someone's shell gives a build that nobody else can reproduce. Keep `RUSTC`, `RUSTC_WRAPPER` and `RUSTFLAGS` unset, and put options in `Cargo.toml` or `.cargo/config.toml`, where they're reviewed.

### Differs
ANSSI requires these variables to be left alone. Compiler caches such as `sccache` work by setting `RUSTC_WRAPPER`, so a strict reading rules them out. Don't use one for the builds you release.

## TOOL-06 Read automatic fixes before you commit them
level: must
sources: anssi:DENV-AUTOFIX, microsoft:M-DESIGN-FOR-AI
related: AI-03

`cargo fix` and `cargo clippy --fix` can change what a program does, and so can an AI agent. Run them on a clean working tree, read the diff, and run the tests.

### Prefer
```bash
git diff --quiet && cargo clippy --fix
git diff
cargo test
```
> `git diff --quiet` Stops if you have unstaged edits, so the diff shows only the fixes

## TOOL-07 Start new crates on the latest edition
level: should
sources: microsoft:M-LATEST-EDITION, microsoft:M-MSRV

The 2024 edition requires `unsafe extern` and `#[unsafe(no_mangle)]`, and it warns about unsafe operations inside an `unsafe fn` that have no block of their own. Declare the oldest compiler you support with `rust-version`, and test against it.

### Prefer
```toml
[package]
name = "parser"
edition = "2024"
rust-version = "1.90"
```
> `edition = "2024"` What cargo new picks for you
> `rust-version = "1.90"` An older compiler gives a clear error instead of a strange one

### Differs
ANSSI recommends no particular edition, as long as you follow the rules for the one you choose.
