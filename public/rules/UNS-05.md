# UNS-05 Keep unsafe blocks small

Level: Should
Checked by: `clippy::multiple_unsafe_ops_per_block`

Put only the operation that needs it inside the block. A long block hides which line carries the risk, and it lets new unsafe operations slip in unnoticed.

Avoid:

```rust
// SAFETY: `checked_len` never exceeds `v.len()`.
let head = unsafe { v.get_unchecked(..checked_len(&v)) };
```

- `checked_len(&v)`: Runs inside the block, so a reviewer has to check it too

Prefer:

```rust
let len = checked_len(&v);
// SAFETY: `checked_len` never exceeds `v.len()`.
let head = unsafe { v.get_unchecked(..len) };
```

- `unsafe { v.get_unchecked(..len) }`: Only the operation that needs it is inside

Sources:
- Chromium (Google): [Using unsafe code in first-party Chromium code](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/unsafe.md)
- ANSSI LANG-UNSAFE: [Don't use unsafe blocks](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE)
