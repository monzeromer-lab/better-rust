# TOOL-01 Build releases with a pinned stable toolchain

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
