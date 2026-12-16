# DOC-05 Give each public item one path

Level: Should

If `db::Connection` is also `Connection`, readers have to work out whether they're the same type. Keep modules private and re-export each item once, by name. Don't offer a prelude or a glob re-export, because what they export changes without anyone deciding it.

Avoid:

```rust
pub mod db {
    pub struct Connection;
}
pub use db::*;
```

- `pub mod db`: The type is at db::Connection, and at Connection too

Prefer:

```rust
mod db {
    pub struct Connection;
}
pub use db::Connection;
```

- `pub use db::Connection;`: One path, and you can move the file without breaking it

Sources:
- Microsoft M-SINGLE-ITEM-PATH: [Items are only visible through one path](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-SINGLE-ITEM-PATH)
- Microsoft M-NO-GLOB-REEXPORTS: [Don't glob re-export items](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-NO-GLOB-REEXPORTS)
- Microsoft M-NO-PRELUDE: [Don't define preludes](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-NO-PRELUDE)
- Google: [Don’t use glob imports](https://google.github.io/styleguide/rustguide.html#dont-use-glob-imports)
