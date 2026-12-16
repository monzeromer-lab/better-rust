# FFI-06 Free memory on the side that allocated it

Level: Must

Rust and C may use different allocators, so freeing across the boundary corrupts memory. Every `into_raw` needs exactly one matching `from_raw`, and `from_raw` must only ever see a pointer that came from `into_raw`. Export a `_free` function for what you allocate, and wrap what C allocates in a type whose `Drop` calls C's own free.

Prefer:

```rust
pub struct Engine { speed: u32 }

#[unsafe(no_mangle)]
pub extern "C" fn engine_new() -> *mut Engine {
    Box::into_raw(Box::new(Engine { speed: 0 }))
}

/// # Safety
///
/// `engine` must be null, or come from `engine_new` and not be freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn engine_free(engine: *mut Engine) {
    if !engine.is_null() {
        // SAFETY: by contract it came from `Box::into_raw` and is still live.
        drop(unsafe { Box::from_raw(engine) });
    }
}
```

- `Box::into_raw(`: Hands the memory to C
- `drop(unsafe { Box::from_raw(engine) });`: Takes it back, so Rust frees what Rust allocated

Sources:
- ANSSI FFI-MEM-OWNER: [Ensure clear data ownership in FFI](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-MEM-OWNER)
- ANSSI MEM-INTOFROMRAWALWAYS: [Always call from_raw on into_rawed value](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-INTOFROMRAWALWAYS)
- ANSSI MEM-INTOFROMRAWONLY: [Call from_raw only on into_rawed value](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-INTOFROMRAWONLY)
- ANSSI FFI-MEM-WRAPPING: [Wrap foreign data in memory releasing wrapper](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-MEM-WRAPPING)
