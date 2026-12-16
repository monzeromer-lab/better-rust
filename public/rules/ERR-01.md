# ERR-01 Return `Result` for anything that can fail at runtime

Level: Must
Checked by: `clippy::unwrap_used`

I/O, parsing, network replies and anything a user typed can fail while your code is correct. Those failures belong in the return type, where the caller has to deal with them. Use `Option` when the only useful answer is "there isn't one".

Avoid:

```rust
fn read_port(raw: &str) -> u16 {
    raw.parse().unwrap()
}
```

- `raw.parse().unwrap()`: A typo in the input stops the whole program

Prefer:

```rust
use std::num::ParseIntError;

fn read_port(raw: &str) -> Result<u16, ParseIntError> {
    raw.trim().parse()
}
```

- `Result<u16, ParseIntError>`: The caller can see that this can fail, and how

See also:
- ERR-02 Never `unwrap` data that came from outside the process

Sources:
- Microsoft M-PANIC-ON-BUG: [Detected programming bugs are panics, not errors](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-ON-BUG)
- Google: [Reporting errors](https://google.github.io/styleguide/rustguide.html#reporting-errors)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
