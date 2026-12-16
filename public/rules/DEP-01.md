# DEP-01 Commit `Cargo.lock`

Level: Must
Checked by: `cargo build --locked`

The lock file records the exact version and checksum of every dependency. Without it, two builds of the same commit can contain different code. Commit it for libraries as well as applications, and pass `--locked` in CI so that a stale file fails the build.

See also:
- TOOL-01 Build releases with a pinned stable toolchain

Sources:
- ANSSI DENV-CARGO-LOCK: [Track Cargo.lock in version control system](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-LOCK)
- NIST PS.1.1: [Store all forms of code with least-privilege access and version control](https://csrc.nist.gov/pubs/sp/800/218/final)
