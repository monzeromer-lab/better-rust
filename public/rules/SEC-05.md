# SEC-05 Don't leak on purpose

Level: Must
Checked by: `clippy::mem_forget`

`mem::forget` skips the destructor, so locks stay held, files stay open and secrets stay in memory. `Box::leak` and `ManuallyDrop` carry the same risk more visibly. If you use `ManuallyDrop`, release the value yourself on every path.

Prefer:

```toml
[lints.clippy]
mem_forget = "deny"
```

- `mem_forget = "deny"`: Forgetting a value skips its Drop, and whatever Drop was wiping or closing

Note: Leaking one value for the whole life of a program is common in applications, and ANSSI's rule doesn't allow it. `std::sync::LazyLock` or `OnceLock` usually does the same job without a leak.

See also:
- SEC-02 Wipe secrets from memory when you're done

Sources:
- ANSSI MEM-FORGET: [Do not use mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET)
- ANSSI MEM-LEAK: [Do not use leak function](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-LEAK)
- ANSSI MEM-FORGET-LINT: [Use clippy lint to detect use of mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET-LINT)
- ANSSI MEM-MANUALLYDROP: [Do release value wrapped in ManuallyDrop](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-MANUALLYDROP)
