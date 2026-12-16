# OWN-06 Implement the standard trait, not a look-alike method

Level: Should
Checked by: `clippy::should_implement_trait`, `clippy::wrong_self_convention`

`impl FromStr` makes `"…".parse()` work, `impl From` makes `?` and `.into()` work, and `impl Display` gives you `to_string()`. A custom `from_string` gives you none of that.

Prefer:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Level { Info, Warn }

impl FromStr for Level {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "info" => Ok(Self::Info),
            "warn" => Ok(Self::Warn),
            other => Err(format!("unknown level {other:?}")),
        }
    }
}

assert_eq!("warn".parse(), Ok(Level::Warn));
```

- `impl FromStr for Level`: This is what makes "warn".parse() work

Note: The error is a `String` to keep the example short. ERR-05 shows what a library should return.

See also:
- ERR-05 Give a library its own error types

Sources:
- Google: [Implement known standard library traits instead of custom methods](https://google.github.io/styleguide/rustguide.html#implement-known-standard-library-traits-instead-of-custom-methods)
- Rust project C-CONV-TRAITS: [Conversions use the standard traits From, AsRef, AsMut](https://rust-lang.github.io/api-guidelines/interoperability.html#conversions-use-the-standard-traits-from-asref-asmut-c-conv-traits)
- Microsoft M-FROM-ERROR: [Canonical error conversion uses `From`, not `map_err`](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-FROM-ERROR)
