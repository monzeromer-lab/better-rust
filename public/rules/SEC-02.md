# SEC-02 Wipe secrets from memory when you're done

Level: Should

Freed memory keeps its contents until something overwrites it, and the compiler may remove a plain "set to zero" because nothing reads the result. Use the `zeroize` crate, which is written so the write survives. Don't rely on `Drop` alone for this: it doesn't run on abort, in a reference cycle, or after `mem::forget`. Wipe explicitly at the end of the critical step as well.

Prefer:

```rust
use zeroize::{Zeroize, Zeroizing};

let mut key = Zeroizing::new([7u8; 32]);
// … use the key …
key.zeroize(); // Now, not whenever `key` goes out of scope.
assert_eq!(*key, [0u8; 32]);
```

- `Zeroizing::new`: Wipes the key on drop, even if you forget

Where sources differ: This was rule R23 in ANSSI's 2020 PDF. The current web edition no longer has it. It's kept here at a lower level, because the risk hasn't gone away.

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs
- SEC-05 Don't leak on purpose

Sources:
- ANSSI (2020 PDF) R23: [Zero out memory of sensitive data after use](https://cyber.gouv.fr/sites/default/files/2020/06/anssi-guide-programming_rules_to_develop_secure_applications_with_rust-v1.0.pdf)
- ANSSI LANG-DROP-SEC: [Do not rely only on Drop to ensure security](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-SEC)
- zeroize: [zeroize crate](https://docs.rs/zeroize/latest/zeroize/)
