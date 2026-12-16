# Foreign function interface

Nothing checks the other side of a foreign call. Keep it thin and trust nothing that crosses it.

## FFI-01 Split bindings from the safe wrapper

Level: Should

Use one layer that mirrors the C header exactly, usually a `foo-sys` crate, and one above it that offers ordinary safe Rust. Business logic lives in neither. Reviewers then know where the unsafe code is, and everyone else never touches it.

Prefer:

```rust
mod sys {
    use std::ffi::c_int;

    unsafe extern "C" {
        pub safe fn abs(value: c_int) -> c_int;
    }
}

/// The absolute value, or `None` if it doesn't fit in an `i32`.
pub fn abs(value: i32) -> Option<i32> {
    // C leaves `abs(INT_MIN)` undefined, so never pass it on.
    (value != i32::MIN).then(|| sys::abs(value))
}
```

- `mod sys`: Only the foreign declarations live here
- `(value != i32::MIN)`: The wrapper refuses the one input C can't handle

See also:
- UNS-04 Wrap unsafe code in a safe API that can't be misused

Sources:
- ANSSI FFI-SAFEWRAPPING: [Provide safe wrapping to foreign library](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-SAFEWRAPPING)
- Microsoft M-FFI-NAMING: [FFI crates follow established naming conventions](https://microsoft.github.io/rust-guidelines/guidelines/ffi/index.html#M-FFI-NAMING)
- Microsoft M-FFI-TRANSLATES: [Business logic belongs in core crates, FFI only translates](https://microsoft.github.io/rust-guidelines/guidelines/ffi/index.html#M-FFI-TRANSLATES)
- Chromium (Google): [Rust API design principles](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/api_design.md)

## FFI-02 Generate the bindings

Level: Should
Checked by: `improper_ctypes`, `improper_ctypes_definitions`

A hand-written signature that disagrees with the header is undefined behaviour, and no compiler will tell you. Use `bindgen` for C, `cxx` for C++, and `cbindgen` to export a header for your own library. Regenerate in CI so the two can't drift apart.

Prefer:

```bash
bindgen wrapper.h --output src/bindings.rs
cbindgen --lang c --output include/mylib.h
```

- `bindgen wrapper.h`: Reads the C header, so the two sides can't drift apart
- `cbindgen`: The same in the other direction, for C code that calls yours

Sources:
- ANSSI FFI-AUTOMATE: [Use automatic binding generator tools](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-AUTOMATE)
- ANSSI FFI-TCONS: [Use consistent types at FFI boundaries](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-TCONS)
- Chromium (Google): [Rust API design principles](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/api_design.md)
- Microsoft M-UNSAFE: [Unsafe needs reason, should be avoided](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE)

## FFI-03 Pass only C-compatible types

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

## FFI-04 Never take a Rust `enum`, `bool` or reference from C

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

## FFI-05 Check every foreign pointer before you use it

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

## FFI-06 Free memory on the side that allocated it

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

## FFI-07 Stop panics at the boundary

Level: Must

A panic that reaches the edge of an `extern "C"` function aborts the whole process, including the host program. If the host must survive, catch the panic there and return an error code. `catch_unwind` can't help when the crate is built with `panic = "abort"`.

Prefer:

```rust
use std::ffi::c_int;
use std::panic;

fn work(input: c_int) -> c_int {
    assert!(input >= 0, "negative input {input}");
    input * 2
}

/// Returns the result, or -1 if the library hit a bug.
#[unsafe(no_mangle)]
pub extern "C" fn mylib_work(input: c_int) -> c_int {
    panic::catch_unwind(|| work(input)).unwrap_or(-1)
}
```

- `panic::catch_unwind`: Turns a panic into a code that C understands

Where sources differ: ANSSI's 2020 PDF describes unwinding into C as undefined behaviour. Since Rust 1.81 it's an abort instead, which is safe but still takes the host down.

See also:
- ERR-07 Don't use `catch_unwind` as error handling

Sources:
- ANSSI FFI-NOPANIC: [Handle panic! correctly in FFI](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-NOPANIC)
- Microsoft M-PANIC-CONTINUATION: [Panic continuation is last resort](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-CONTINUATION)

