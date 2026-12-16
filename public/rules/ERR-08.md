# ERR-08 Never discard a `Result` silently

Level: Must
Checked by: `unused_must_use`, `clippy::let_underscore_must_use`, `clippy::map_err_ignore`

An ignored error becomes a mystery later. Propagate it, handle it, or log it. Mark your own functions `#[must_use]` when dropping the return value is always a mistake.

Avoid:

```rust
let _ = std::fs::remove_file("session.lock");
```

- `let _ =`: If the lock is still there, nobody finds out

Prefer:

```rust
use std::{fs, io};

fn unlock() -> io::Result<()> {
    match fs::remove_file("session.lock") {
        // Already gone is the state we wanted.
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
```

- `io::ErrorKind::NotFound`: The one failure that doesn't matter, by name
- `other => other,`: Every other failure reaches the caller

Exceptions: An error that truly can't matter may be dropped, with the reason beside it. OWN-04 has an example.

Sources:
- ANSSI: [Error handling: a Result must be tested, never ignored](https://anssi-fr.github.io/rust-guide/errors.html)
- Google: [#[must_use] on functions](https://google.github.io/styleguide/rustguide.html#must_use-on-functions)
