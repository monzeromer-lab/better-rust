# UNS-07 Don't implement `Send` or `Sync` by hand

Level: Should
Can be checked by, but off in the setup file: `clippy::non_send_fields_in_send_ty`

The compiler works these out from a type's fields. A manual implementation turns the data-race check off for that type and for everything that contains it.

Avoid:

```rust
use std::rc::Rc;

struct Shared(Rc<u32>);
// Wrong: cloning an `Rc` from two threads is a data race.
unsafe impl Send for Shared {}
```

- `unsafe impl Send`: Turns off the check that would have caught this

Prefer:

```rust
use std::sync::Arc;

struct Shared(Arc<u32>);
```

- `Arc<u32>`: Already Send, so there's nothing to promise

Exceptions: A real synchronisation primitive, or a wrapper around a foreign handle, may need one. Justify it in writing, as UNS-02 asks.

See also:
- CON-04 Make public types and futures `Send`

Sources:
- ANSSI LANG-SYNC-TRAITS: [Justify Send and Sync implementation](https://anssi-fr.github.io/rust-guide/standard.html#LANG-SYNC-TRAITS)
- Microsoft M-UNSAFE: [Unsafe needs reason, should be avoided](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE)
