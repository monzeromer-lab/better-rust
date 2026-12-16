# UNS-05 Keep unsafe blocks small

Level: Should
Checked by: `clippy::multiple_unsafe_ops_per_block`

Put only the operation that needs it inside the block. A long block hides which line carries the risk, and it lets new unsafe operations slip in unnoticed.

Avoid:

```rust
// SAFETY: `v` is not empty, so index 0 is in bounds.
let (first, text) = unsafe { (*v.get_unchecked(0), std::str::from_utf8_unchecked(v)) };
```

- `from_utf8_unchecked(v)`: Also needs valid UTF-8, which the comment doesn't mention

Prefer:

```rust
// SAFETY: `v` is not empty, so index 0 is in bounds.
let first = unsafe { *v.get_unchecked(0) };
let text = std::str::from_utf8(v)?;
```

- `unsafe { *v.get_unchecked(0) }`: One operation, and the comment covers all of it
- `from_utf8(v)?`: On its own it had no proof, so now it's checked

Sources:
- Chromium (Google): [Using unsafe code in first-party Chromium code](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/unsafe.md)
- ANSSI LANG-UNSAFE: [Don't use unsafe blocks](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE)
