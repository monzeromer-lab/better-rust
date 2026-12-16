# API-05 Implement the common traits

Level: Should
Checked by: `missing_debug_implementations`

Users of your crate can't add `Debug`, `Clone`, `PartialEq` or `Hash` to your type, because of the orphan rule. Derive the ones that make sense before you publish. Every public type should have `Debug`, written by hand if the type holds a secret (see SEC-01).

Prefer:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}
```

- `Debug, Clone, PartialEq, Eq, Hash`: Other crates can't add these for you later

Where sources differ: Google's guide separates library code, which should anticipate these needs, from application code, which adds traits when something needs them.

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs

Sources:
- Rust project C-COMMON-TRAITS: [Types eagerly implement common traits](https://rust-lang.github.io/api-guidelines/interoperability.html#types-eagerly-implement-common-traits-c-common-traits)
- Microsoft M-PUBLIC-DEBUG: [Public types are Debug](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-PUBLIC-DEBUG)
- Google: [Use #[derive()] if possible](https://google.github.io/styleguide/rustguide.html#use-derive-if-possible)
