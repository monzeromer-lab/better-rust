# ERR-06 Use `anyhow` in applications, not in libraries

Level: Consider

An application mostly reports errors, so one catch-all type with context is enough. A library's callers need to tell failures apart, and a catch-all type takes that away. Pick one application-level error crate and stay with it.

Prefer:

```rust
use anyhow::Context;

fn port_from(text: &str) -> anyhow::Result<u16> {
    text.trim()
        .parse()
        .with_context(|| format!("PORT must be a number from 0 to 65535, got {text:?}"))
}
```

- `.with_context(`: Adds what you were doing to the parser's own message

Where sources differ: ANSSI advises against catch-all error wrappers in complex systems as well as in libraries. Microsoft allows them in applications. For a security-critical application, follow ANSSI.

See also:
- ERR-05 Give a library its own error types

Sources:
- Microsoft M-APP-ERROR: [Applications may use Anyhow or derivatives](https://microsoft.github.io/rust-guidelines/guidelines/apps/index.html#M-APP-ERROR)
- ANSSI LANG-ERRWRAP: [Implement custom Error type wrapping all possible errors](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ERRWRAP)
