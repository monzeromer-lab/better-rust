# FFI-03 Pass only C-compatible types

Level: Must
Checked by: `improper_ctypes_definitions`

Rust doesn't promise a layout for ordinary structs, so mark shared ones `#[repr(C)]`. Use `c_int` and `c_long` from `std::ffi` rather than guessing that `long` is 64 bits, because on Windows it isn't. Don't pass a type that implements `Drop` by value. To let C find a function by its name, mark it `#[unsafe(no_mangle)]`. It's `unsafe` because two functions with the same name would clash, so give yours a prefix.

Prefer:

```rust
use std::ffi::{c_int, c_long};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub channel: c_int,
    pub value: c_long,
}
```

- `#[repr(C)]`: Without this, Rust may reorder the fields
- `value: c_long`: 32 or 64 bits, whichever the platform's C uses

Sources:
- ANSSI FFI-CTYPE: [Use only C-compatible types in FFI](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-CTYPE)
- ANSSI FFI-PFTYPE: [Use portable aliases c_ when binding to platform-dependent types](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-PFTYPE)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- ANSSI FFI-MEM-NODROP: [Do not use types that implement Drop at FFI boundary](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-MEM-NODROP)
