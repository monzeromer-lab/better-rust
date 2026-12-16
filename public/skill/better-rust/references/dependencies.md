# Dependencies

A dependency runs with all of your program's rights. Add one the way you'd give someone commit access.

## DEP-01 Commit `Cargo.lock`

Level: Must
Checked by: `cargo build --locked`

The lock file records the exact version and checksum of every dependency. Without it, two builds of the same commit can contain different code. Commit it for libraries as well as applications, and pass `--locked` in CI so that a stale file fails the build.

See also:
- TOOL-01 Build releases with a pinned stable toolchain

Sources:
- ANSSI DENV-CARGO-LOCK: [Track Cargo.lock in version control system](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-LOCK)
- NIST PS.1.1: [Store all forms of code with least-privilege access and version control](https://csrc.nist.gov/pubs/sp/800/218/final)

## DEP-02 Check for known vulnerabilities on every build

Level: Must
Checked by: `cargo deny check advisories`

`cargo audit` and `cargo deny` compare your lock file with the RustSec advisory database. Run one in CI and also on a daily schedule, since an advisory can appear when your code hasn't changed.

Prefer:

```bash
cargo deny check advisories
```

- `advisories`: Compares your Cargo.lock with the RustSec database

Where sources differ: ANSSI and Microsoft name `cargo-audit`. `cargo-deny` reads the same database and can also check licences, sources and duplicate versions, so either one meets the rule.

See also:
- DEP-03 Vet a crate before you add it, and record that you did
- DEP-04 Update on a schedule

Sources:
- ANSSI LIBS-AUDIT: [Check for security vulnerability reports on dependencies (cargo-audit)](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT)
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)
- NIST PW.4.4: [Verify acquired components throughout their life cycles](https://csrc.nist.gov/pubs/sp/800/218/final)

## DEP-03 Vet a crate before you add it, and record that you did

Level: Should
Checked by: `cargo vet`

Ask whether you need it, who maintains it, how much `unsafe` it contains, and what its build script does. Keep the answer in the repository. Mozilla's `cargo vet` tracks audits and lets you import those of other organisations. Chromium sends every new crate through a third-party review.

Prefer:

```bash
cargo tree --edges normal --depth 2
cargo vet
```

- `cargo tree`: Shows what else the crate would bring in
- `cargo vet`: Fails if a crate has no recorded audit or exemption

Where sources differ: ANSSI makes vetting direct dependencies mandatory and recommends it for transitive ones. Treat this rule as a "must" when you build something security-critical.

See also:
- DEP-02 Check for known vulnerabilities on every build

Sources:
- ANSSI LIBS-VETTING-DIRECT: [Validation of Direct Third-Party Dependencies](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-DIRECT)
- ANSSI LIBS-VETTING-TRANSITIVE: [Validation of Transitive Third-Party Dependencies](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-TRANSITIVE)
- Mozilla: [cargo vet](https://mozilla.github.io/cargo-vet/)
- Chromium (Google): [Importing new third-party crates](https://chromium.googlesource.com/chromium/src.git/+/main/third_party/rust/README-importing-new-crates.md)

## DEP-04 Update on a schedule

Level: Should
Checked by: `cargo update --dry-run`

Small, regular updates are easy to review. One large jump forced by a security fix isn't. Either update an outdated dependency or write down why you're staying on the old version.

Prefer:

```bash
cargo update --dry-run --verbose
cargo outdated --root-deps-only
```

- `--dry-run`: Shows what would change, and changes nothing

See also:
- DEP-02 Check for known vulnerabilities on every build

Sources:
- ANSSI LIBS-OUTDATED: [Check for outdated dependencies (cargo-outdated)](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-OUTDATED)
- NIST PW.4.4: [Verify acquired components throughout their life cycles](https://csrc.nist.gov/pubs/sp/800/218/final)

## DEP-05 Make features additive, and turn on only what you use

Level: Should
Checked by: `cargo hack check --feature-powerset`

Cargo merges the features that every crate in the build asks for, so a feature that removes something breaks an unrelated crate. Offer `std`, never `no-std`. When you depend on others, consider `default-features = false`: less code to compile is also less code to trust.

Prefer:

```toml
[features]
default = ["std"]
std = []

[dependencies]
serde = { version = "1", default-features = false, features = ["derive"] }
```

- `default-features = false`: Compile only what you use
- `std = []`: Adds something when it's on, and never takes anything away

See also:
- API-10 Check for breaking changes before you publish

Sources:
- Microsoft M-FEATURES-ADDITIVE: [Features are additive](https://microsoft.github.io/rust-guidelines/guidelines/libs/building/index.html#M-FEATURES-ADDITIVE)
- Rust project C-FEATURE: [Feature names are free of placeholder words](https://rust-lang.github.io/api-guidelines/naming.html#feature-names-are-free-of-placeholder-words-c-feature)
- Microsoft M-CARGO-WORKSPACE: [Common settings come from the workspace Cargo.toml](https://microsoft.github.io/rust-guidelines/guidelines/project/index.html#M-CARGO-WORKSPACE)

## DEP-06 Share versions and lints across the workspace

Level: Should

Several small crates build faster than one large one and can't depend on each other in a circle. Declare versions and lints once at the root, so that splitting a crate doesn't mean keeping the copies in step.

Prefer:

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

- `serde = { version = "1", default-features = false }`: The version is written once
- `[lints]`: Crates don't inherit lints unless they ask

Sources:
- Microsoft M-CARGO-WORKSPACE: [Common settings come from the workspace Cargo.toml](https://microsoft.github.io/rust-guidelines/guidelines/project/index.html#M-CARGO-WORKSPACE)
- Microsoft M-CRATES-IN-WORKSPACE: [The workspace lists and versions all crates](https://microsoft.github.io/rust-guidelines/guidelines/project/index.html#M-CRATES-IN-WORKSPACE)
- Microsoft M-SMALLER-CRATES: [If in doubt, split the crate](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-SMALLER-CRATES)

