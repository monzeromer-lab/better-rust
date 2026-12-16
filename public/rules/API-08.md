# API-08 Leave room for public types to grow

Level: Consider
Can be checked by, but off in the setup file: `clippy::exhaustive_enums`

Adding a variant to a public enum, or a field to a public struct, breaks every caller that matched or built it. Use `#[non_exhaustive]` or private fields where you expect growth. Keep third-party types out of your public API for the same reason: their breaking release becomes yours.

Prefer:

```rust
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Gzip,
}
```

- `#[non_exhaustive]`: Other crates need a wildcard arm, so a new variant won't break them

Exceptions: Skip it for sets that really are closed, such as the days of the week. There, an exhaustive `match` is a benefit to the caller.

See also:
- API-09 Match every variant of your own enums
- API-10 Check for breaking changes before you publish

Sources:
- Google: [Apply #[non_exhaustive] to publicly-exposed enums](https://google.github.io/styleguide/rustguide.html#apply-non_exhaustive-to-publicly-exposed-enums)
- Rust project C-STRUCT-PRIVATE: [Structs have private fields](https://rust-lang.github.io/api-guidelines/future-proofing.html#structs-have-private-fields-c-struct-private)
- Microsoft M-DONT-LEAK-TYPES: [Don't leak external types](https://microsoft.github.io/rust-guidelines/guidelines/libs/interop/index.html#M-DONT-LEAK-TYPES)
