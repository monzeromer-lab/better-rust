# FFI-04 Never take a Rust `enum`, `bool` or reference from C

Level: Must

Some bit patterns aren't valid for these types, and merely holding one is undefined behaviour. By the time you check it, it's too late. Accept an integer or a raw pointer, then convert it.

Avoid:

```rust
#[repr(C)]
pub enum Mode { Read = 0, Write = 1 }

// If C passes 7, this is undefined behaviour before the first line runs.
#[unsafe(no_mangle)]
pub extern "C" fn mylib_open(mode: Mode) {}
```

- `mode: Mode`: C can send any number, and only 0 and 1 are valid here

Prefer:

```rust
use std::ffi::c_int;

#[derive(Debug, PartialEq)]
pub enum Mode { Read, Write }

impl TryFrom<c_int> for Mode {
    type Error = c_int;

    fn try_from(raw: c_int) -> Result<Self, c_int> {
        match raw {
            0 => Ok(Self::Read),
            1 => Ok(Self::Write),
            other => Err(other),
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mylib_open(mode: c_int) -> c_int {
    match Mode::try_from(mode) {
        Ok(_mode) => 0,
        Err(_) => -1,
    }
}
```

- `mode: c_int`: Any number is a valid c_int
- `other => Err(other),`: The 7 ends up here, not in undefined behaviour

Where sources differ: ANSSI also accepts these types when the other side gives a strong guarantee that the value is valid. This guide asks you to convert every time, because the check is cheap and the C code can change.

See also:
- FFI-05 Check every foreign pointer before you use it

Sources:
- ANSSI FFI-NOENUM: [Do not use incoming Rust enum at FFI boundary](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-NOENUM)
- ANSSI FFI-CKNONROBUST: [Do not use unchecked non-robust foreign values](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-CKNONROBUST)
- ANSSI FFI-INPUT-PTR: [Use raw pointer to encode pointers coming from the external language](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-INPUT-PTR)
- ANSSI FFI-CKINRUST: [Check foreign values in Rust](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-CKINRUST)
