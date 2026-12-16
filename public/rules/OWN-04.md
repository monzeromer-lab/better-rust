# OWN-04 Never panic in `Drop`

Level: Must

A panic in `drop` while another panic is unwinding aborts the process, and whatever was left to clean up stays as it was. If cleanup can fail, offer an explicit `close()` that returns a `Result`, and have `Drop` do its best as a fallback.

Prefer:

```rust
use std::io::{self, Write};

pub struct Journal<W: Write> {
    out: Option<W>,
}

impl<W: Write> Journal<W> {
    /// Flushes and closes. Call this if you need to know that it worked.
    pub fn close(mut self) -> io::Result<()> {
        match self.out.take() {
            Some(mut out) => out.flush(),
            None => Ok(()),
        }
    }
}

impl<W: Write> Drop for Journal<W> {
    fn drop(&mut self) {
        if let Some(out) = &mut self.out
            && let Err(e) = out.flush()
        {
            // Not `eprintln!`, which panics if stderr is closed.
            #[expect(clippy::let_underscore_must_use, reason = "drop has nobody to tell")]
            let _ = writeln!(io::stderr(), "journal not flushed: {e}");
        }
    }
}
```

- `pub fn close(mut self)`: The only place a caller can see the error
- `#[expect(`: ERR-08 forbids this, so the exception gives its reason

Sources:
- ANSSI LANG-DROP-NO-PANIC: [Do not panic in Drop implementation](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-NO-PANIC)
- Rust project C-DTOR-FAIL: [Destructors never fail](https://rust-lang.github.io/api-guidelines/dependability.html#destructors-never-fail-c-dtor-fail)
- ANSSI LANG-DROP: [Justify Drop implementation](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP)
