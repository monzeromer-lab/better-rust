# DOC-03 Document every public item in the standard layout

Level: Should
Checked by: `clippy::missing_errors_doc`, `clippy::missing_panics_doc`
Can be checked by, but off in the setup file: `missing_docs`

Start with one short sentence, because it's the one shown in lists. Then add `# Examples`, `# Errors`, `# Panics` and `# Safety` where they apply. Editors, docs.rs and language models all look for those headings.

Prefer:

```rust
/// Parses a duration such as `90s` or `5m`, in seconds.
///
/// # Errors
///
/// Returns the input if the unit is missing or the number is invalid.
///
/// # Examples
///
/// ```
/// assert_eq!(seconds("5m"), Ok(300));
/// ```
pub fn seconds(text: &str) -> Result<u64, &str> {
    let (digits, unit) = match text.strip_suffix('m') {
        Some(rest) => (rest, 60),
        None => (text.strip_suffix('s').ok_or(text)?, 1),
    };
    digits.parse::<u64>().ok().and_then(|n| n.checked_mul(unit)).ok_or(text)
}
```

- `# Errors`: When it fails, and what comes back
- `assert_eq!(seconds("5m"), Ok(300));`: cargo test runs this, so it can't go out of date

See also:
- ERR-03 Panic on bugs, not on bad input
- UNS-03 Document the contract of every `unsafe fn`

Sources:
- Microsoft M-CANONICAL-DOCS: [Documentation has canonical sections](https://microsoft.github.io/rust-guidelines/guidelines/docs/index.html#M-CANONICAL-DOCS)
- Microsoft M-FIRST-DOC-SENTENCE: [First sentence is one line; approx. 15 words](https://microsoft.github.io/rust-guidelines/guidelines/docs/index.html#M-FIRST-DOC-SENTENCE)
- Rust project C-FAILURE: [Function docs include error, panic, and safety considerations](https://rust-lang.github.io/api-guidelines/documentation.html#function-docs-include-error-panic-and-safety-considerations-c-failure)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- Google: [When and how to write documentation](https://google.github.io/styleguide/rustguide.html#when-and-how-to-write-documentation)
