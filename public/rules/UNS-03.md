# UNS-03 Document the contract of every `unsafe fn`

Level: Must
Checked by: `clippy::missing_safety_doc`, `unsafe_op_in_unsafe_fn`

`unsafe` on a function hands a duty to the caller. The `# Safety` section lists that duty in full. If a condition isn't written there, the caller can't be expected to meet it, and you can't rely on it.

Prefer:

```rust
/// Reads the `u32` at `ptr`.
///
/// # Safety
///
/// `ptr` must be non-null, aligned for `u32`, and point to an initialised
/// `u32` that no other thread writes to during the call.
pub unsafe fn read_reg(ptr: *const u32) -> u32 {
    // SAFETY: the caller upholds the requirements listed above.
    unsafe { ptr.read_volatile() }
}
```

- `# Safety`: What the caller has to guarantee
- `unsafe { ptr.read_volatile() }`: Still needs a block of its own inside an unsafe fn

See also:
- UNS-02 Put a `SAFETY:` comment on every unsafe block
- DOC-03 Document every public item in the standard layout

Sources:
- Rust project C-FAILURE: [Function docs include error, panic, and safety considerations](https://rust-lang.github.io/api-guidelines/documentation.html#function-docs-include-error-panic-and-safety-considerations-c-failure)
- Microsoft M-CANONICAL-DOCS: [Documentation has canonical sections](https://microsoft.github.io/rust-guidelines/guidelines/docs/index.html#M-CANONICAL-DOCS)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- ANSSI LANG-UNSAFE-ENCP: [Encapsulation of unsafe features](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE-ENCP)
