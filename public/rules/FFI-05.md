# FFI-05 Check every foreign pointer before you use it

Level: Must
Checked by: `clippy::not_unsafe_ptr_arg_deref`

Test for null first. Your documentation has to state what you can't test, such as the length and who may write to the memory. A function pointer from C should be `Option<unsafe extern "C" fn(…)>`, so that null becomes `None`.

Prefer:

```rust
use std::slice;

/// Adds up `len` bytes at `data`. Returns 0 if `data` is null.
///
/// # Safety
///
/// If `data` is not null, it must point to `len` initialised bytes that
/// nothing writes to during the call, and `len` must not exceed `isize::MAX`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mylib_checksum(data: *const u8, len: usize) -> u32 {
    if data.is_null() {
        return 0;
    }
    // SAFETY: not null, and the caller guarantees the rest.
    let bytes = unsafe { slice::from_raw_parts(data, len) };
    bytes.iter().fold(0, |sum, &b| sum.wrapping_add(u32::from(b)))
}
```

- `data.is_null()`: The one thing you can check from this side
- `# Safety`: Everything you can't check is the caller's to promise

See also:
- FFI-04 Never take a Rust `enum`, `bool` or reference from C

Sources:
- ANSSI FFI-CK-PTR-VALID: [Check foreign pointers](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-CK-PTR-VALID)
- ANSSI FFI-CKFUNPTR: [Check foreign function pointers](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-CKFUNPTR)
- ANSSI FFI-MARKEDFUNPTR: [Mark function pointer types in FFI as extern and unsafe](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-MARKEDFUNPTR)
