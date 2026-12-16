# Dependencies
slug: dependencies
lead: A dependency runs with all of your program's rights. Add one the way you'd give someone commit access.
group: safe

## DEP-01 Commit `Cargo.lock`
level: must
enforce: cargo build --locked
sources: anssi:DENV-CARGO-LOCK, nist:PS.1.1
related: TOOL-01

The lock file records the exact version and checksum of every dependency. Without it, two builds of the same commit can contain different code. Commit it for libraries as well as applications, and pass `--locked` in CI so that a stale file fails the build.

## DEP-02 Check for known vulnerabilities on every build
level: must
enforce: cargo deny check advisories
sources: anssi:LIBS-AUDIT, microsoft:M-STATIC-VERIFICATION, nist:PW.4.4
related: DEP-03, DEP-04

`cargo audit` and `cargo deny` compare your lock file with the RustSec advisory database. Run one in CI and also on a daily schedule, since an advisory can appear when your code hasn't changed.

### Prefer
```bash
cargo deny check advisories
```
> `advisories` Compares your Cargo.lock with the RustSec database

### Differs
ANSSI and Microsoft name `cargo-audit`. `cargo-deny` reads the same database and can also check licences, sources and duplicate versions, so either one meets the rule.

## DEP-03 Vet a crate before you add it, and record that you did
level: should
enforce: cargo vet
sources: anssi:LIBS-VETTING-DIRECT, anssi:LIBS-VETTING-TRANSITIVE, mozilla:cargo-vet, chromium:crates

Ask whether you need it, who maintains it, how much `unsafe` it contains, and what its build script does. Keep the answer in the repository. Mozilla's `cargo vet` tracks audits and lets you import those of other organisations. Chromium sends every new crate through a third-party review.

### Prefer
```bash
cargo tree --edges normal --depth 2
cargo vet
```
> `cargo tree` Shows what else the crate would bring in
> `cargo vet` Fails if a crate has no recorded audit or exemption

### Differs
ANSSI makes vetting direct dependencies mandatory and recommends it for transitive ones. Treat this rule as a "must" when you build something security-critical.

## DEP-04 Update on a schedule
level: should
enforce: cargo update --dry-run
sources: anssi:LIBS-OUTDATED, nist:PW.4.4

Small, regular updates are easy to review. One large jump forced by a security fix isn't. Either update an outdated dependency or write down why you're staying on the old version.

### Prefer
```bash
cargo update --dry-run --verbose
cargo outdated --root-deps-only
```
> `--dry-run` Shows what would change, and changes nothing

## DEP-05 Make features additive, and turn on only what you use
level: should
enforce: cargo hack check --feature-powerset
sources: microsoft:M-FEATURES-ADDITIVE, api:C-FEATURE, microsoft:M-CARGO-WORKSPACE

Cargo merges the features that every crate in the build asks for, so a feature that removes something breaks an unrelated crate. Offer `std`, never `no-std`. When you depend on others, consider `default-features = false`: less code to compile is also less code to trust.

### Prefer
```toml
[features]
default = ["std"]
std = []

[dependencies]
serde = { version = "1", default-features = false, features = ["derive"] }
```
> `default-features = false` Compile only what you use
> `std = []` Adds something when it's on, and never takes anything away

## DEP-06 Share versions and lints across the workspace
level: should
sources: microsoft:M-CARGO-WORKSPACE, microsoft:M-CRATES-IN-WORKSPACE, microsoft:M-SMALLER-CRATES

Several small crates build faster than one large one and can't depend on each other in a circle. Declare versions and lints once at the root, so that splitting a crate doesn't mean keeping the copies in step.

### Prefer
```toml
# Cargo.toml at the root
[workspace]
members = ["crates/*"]

[workspace.dependencies]
serde = { version = "1", default-features = false }

# crates/parser/Cargo.toml
[dependencies]
serde.workspace = true

[lints]
workspace = true
```
> `serde = { version = "1", default-features = false }` The version is written once
> `[lints]` Crates don't inherit lints unless they ask
