# ERR-03 Panic on bugs, not on bad input

Level: Should
Checked by: `clippy::missing_panics_doc`

A broken invariant inside your own code is a bug. Returning an error for it hands the caller something they can't act on, so stop instead. Better still, choose types that make the bad state impossible to build. Document every panic a caller can trigger under `# Panics`.

Prefer:

```rust
/// Splits `total` into `parts` near-equal shares.
///
/// # Panics
///
/// Panics if `parts` is zero, which is a bug in the caller.
fn split(total: u32, parts: u32) -> Vec<u32> {
    assert!(parts > 0, "split called with zero parts (total {total})");
    (0..parts).map(|i| total / parts + u32::from(i < total % parts)).collect()
}
```

- `# Panics`: The caller is told before they make the mistake
- `(total {total})`: The value that helps you find the bug

Where sources differ: ANSSI's 2020 PDF banned every function that can panic (R14). Its current edition allows a panic when the function's usage conditions have been violated, which is the position taken here. It still says that a library should never use anything that can panic. In high-assurance code, follow that stricter advice and return an error.

See also:
- CON-01 Don't carry on with data behind a poisoned lock
- DOC-03 Document every public item in the standard layout

Sources:
- Microsoft M-PANIC-ON-BUG: [Detected programming bugs are panics, not errors](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-ON-BUG)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)
- Google: [Reporting errors](https://google.github.io/styleguide/rustguide.html#reporting-errors)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)
