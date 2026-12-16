# TOOL-05 Keep build settings in files, not in the environment

Level: Should

A `RUSTFLAGS` set in someone's shell gives a build that nobody else can reproduce. Keep `RUSTC`, `RUSTC_WRAPPER` and `RUSTFLAGS` unset, and put options in `Cargo.toml` or `.cargo/config.toml`, where they're reviewed.

Where sources differ: ANSSI requires these variables to be left alone. Compiler caches such as `sccache` work by setting `RUSTC_WRAPPER`, so a strict reading rules them out. Don't use one for the builds you release.

Sources:
- ANSSI DENV-CARGO-ENVVARS: [Keep default values for compiler environment variables when running cargo](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-ENVVARS)
- NIST PW.6.2: [Decide which compiler and build features to use, and how](https://csrc.nist.gov/pubs/sp/800/218/final)
