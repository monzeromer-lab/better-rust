# UNS-02 Put a `SAFETY:` comment on every unsafe block

Level: Must
Checked by: `clippy::undocumented_unsafe_blocks`

The comment says how this code meets each requirement of the operation it calls. Writing it is often how you find out that it doesn't. Keep it complete and precise, and assume the reader knows Rust.

Avoid:

```rust
fn first(bytes: &[u8]) -> u8 {
    unsafe { *bytes.get_unchecked(0) }
}
```

- `get_unchecked(0)`: Undefined behaviour if the slice is empty

Prefer:

```rust
fn first(bytes: &[u8]) -> Option<u8> {
    if bytes.is_empty() {
        return None;
    }
    // SAFETY: `bytes` is not empty, so index 0 is in bounds.
    Some(unsafe { *bytes.get_unchecked(0) })
}
```

- `bytes.is_empty()`: This check is what the comment below relies on
- `SAFETY:`: States the fact a reviewer has to confirm

Note: This example shows the comment, not a reason to use `unsafe`. Here `bytes.first().copied()` is the right code.

See also:
- UNS-03 Document the contract of every `unsafe fn`
- AI-03 Review generated code as if a stranger sent it

Sources:
- Chromium (Google): [Using unsafe code in first-party Chromium code](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/unsafe.md)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- Google: [Unsafe code](https://google.github.io/styleguide/rustguide.html#unsafe-code)
- Fuchsia (Google): [Unsafe code in Rust](https://fuchsia.googlesource.com/fuchsia/+/master/docs/development/languages/rust/unsafe.md)
