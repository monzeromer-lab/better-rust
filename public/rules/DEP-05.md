# DEP-05 Make features additive, and turn on only what you use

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
