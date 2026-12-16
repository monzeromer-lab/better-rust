# UNS-08 Never create uninitialised values

Level: Must
Checked by: `clippy::uninit_assumed_init`, `clippy::uninit_vec`

`mem::uninitialized` is deprecated and can't be used correctly for most types. `MaybeUninit` is the sound replacement, and each use needs its own justification. Most code needs neither, because an initialised buffer is usually fast enough.

Avoid:

```rust
let mut buf: Vec<u8> = Vec::with_capacity(1024);
unsafe { buf.set_len(1024) };
```

- `buf.set_len(1024)`: These 1,024 bytes were never written

Prefer:

```rust
let mut buf = vec![0u8; 1024];
```

- `vec![0u8; 1024]`: Every byte has a value, and no unsafe is needed

Sources:
- ANSSI MEM-UNINIT: [Do not use uninitialized memory](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-UNINIT)
