# ERR-04 Say why with `expect`, and put values in assertions

Level: Should
Checked by: `clippy::unwrap_used`

When a panic really can't happen, write down why. The message is for whoever reads the crash log after it happened anyway. State the reason or the actual values. Don't repeat the condition.

Avoid:

```rust
let mut parts = "a,b".split(',');
let first = parts.next().unwrap();
```

- `parts.next().unwrap()`: Why can't this fail? The reader has to work it out

Prefer:

```rust
let mut parts = "a,b".split(',');
let first = parts.next().expect("split always yields at least one item");
```

- `"split always yields at least one item"`: The reason it can't fail, where you'll see it if it does

Sources:
- Google: [Prefer expect over unwrap](https://google.github.io/styleguide/rustguide.html#prefer-expect-over-unwrap)
- Google: [Use context strings to clarify assertions](https://google.github.io/styleguide/rustguide.html#use-context-strings-to-clarify-assertions)
- Microsoft M-PANIC-MESSAGE: [Custom panics have a helpful message](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-MESSAGE)
