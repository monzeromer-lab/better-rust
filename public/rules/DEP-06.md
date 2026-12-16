# DEP-06 Share versions and lints across the workspace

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
