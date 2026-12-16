# Foreign function interface
slug: ffi
lead: Nothing checks the other side of a foreign call. Keep it thin and trust nothing that crosses it.
group: safe

## FFI-01 Split bindings from the safe wrapper
level: should
sources: anssi:FFI-SAFEWRAPPING, microsoft:M-FFI-NAMING, microsoft:M-FFI-TRANSLATES, chromium:api-design

Use one layer that mirrors the C header exactly, usually a `foo-sys` crate, and one above it that offers ordinary safe Rust. Business logic lives in neither. Reviewers then know where the unsafe code is, and everyone else never touches it.

### Prefer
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
# assert_eq!(abs(-3), Some(3));
# assert_eq!(abs(i32::MIN), None);
```
> `mod sys` Only the foreign declarations live here
> `(value != i32::MIN)` The wrapper refuses the one input C can't handle

## FFI-02 Generate the bindings
level: should
enforce: improper_ctypes, improper_ctypes_definitions
sources: anssi:FFI-AUTOMATE, anssi:FFI-TCONS, chromium:api-design, microsoft:M-UNSAFE

A hand-written signature that disagrees with the header is undefined behaviour, and no compiler will tell you. Use `bindgen` for C, `cxx` for C++, and `cbindgen` to export a header for your own library. Regenerate in CI so the two can't drift apart.

### Prefer
```bash
bindgen wrapper.h --output src/bindings.rs
cbindgen --lang c --output include/mylib.h
```
> `bindgen wrapper.h` Reads the C header, so the two sides can't drift apart
> `cbindgen` The same in the other direction, for C code that calls yours

## FFI-03 Pass only C-compatible types
level: must
enforce: improper_ctypes_definitions
sources: anssi:FFI-CTYPE, anssi:FFI-PFTYPE, linux:coding-guidelines, anssi:FFI-MEM-NODROP

Rust doesn't promise a layout for ordinary structs, so mark shared ones `#[repr(C)]`. Use `c_int` and `c_long` from `std::ffi` rather than guessing that `long` is 64 bits, because on Windows it isn't. Don't pass a type that implements `Drop` by value. To let C find a function by its name, mark it `#[unsafe(no_mangle)]`. It's `unsafe` because two functions with the same name would clash, so give yours a prefix.

### Prefer
```rust
use std::ffi::{c_int, c_long};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub channel: c_int,
    pub value: c_long,
}
```
> `#[repr(C)]` Without this, Rust may reorder the fields
> `value: c_long` 32 or 64 bits, whichever the platform's C uses

## FFI-04 Never take a Rust `enum`, `bool` or reference from C
level: must
sources: anssi:FFI-NOENUM, anssi:FFI-CKNONROBUST, anssi:FFI-INPUT-PTR, anssi:FFI-CKINRUST
related: FFI-05

Some bit patterns aren't valid for these types, and merely holding one is undefined behaviour. By the time you check it, it's too late. Accept an integer or a raw pointer, then convert it.

### Avoid
```rust
#[repr(C)]
pub enum Mode { Read = 0, Write = 1 }

// If C passes 7, this is undefined behaviour before the first line runs.
#[unsafe(no_mangle)]
pub extern "C" fn mylib_open(mode: Mode) {}
```
> `mode: Mode` C can send any number, and only 0 and 1 are valid here

### Prefer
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
# assert_eq!(mylib_open(7), -1);
# assert_eq!(mylib_open(1), 0);
```
> `mode: c_int` Any number is a valid c_int
> `other => Err(other),` The 7 ends up here, not in undefined behaviour

### Differs
ANSSI also accepts these types when the other side gives a strong guarantee that the value is valid. This guide asks you to convert every time, because the check is cheap and the C code can change.

## FFI-05 Check every foreign pointer before you use it
level: must
enforce: clippy::not_unsafe_ptr_arg_deref
sources: anssi:FFI-CK-PTR-VALID, anssi:FFI-CKFUNPTR, anssi:FFI-MARKEDFUNPTR

Test for null first. Your documentation has to state what you can't test, such as the length and who may write to the memory. A function pointer from C should be `Option<unsafe extern "C" fn(…)>`, so that null becomes `None`.

### Prefer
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
# // SAFETY: the array outlives the call; null is allowed.
# unsafe {
#     assert_eq!(mylib_checksum([1, 2, 3].as_ptr(), 3), 6);
#     assert_eq!(mylib_checksum(std::ptr::null(), 3), 0);
# }
```
> `data.is_null()` The one thing you can check from this side
> `# Safety` Everything you can't check is the caller's to promise

## FFI-06 Free memory on the side that allocated it
level: must
sources: anssi:FFI-MEM-OWNER, anssi:MEM-INTOFROMRAWALWAYS, anssi:MEM-INTOFROMRAWONLY, anssi:FFI-MEM-WRAPPING

Rust and C may use different allocators, so freeing across the boundary corrupts memory. Every `into_raw` needs exactly one matching `from_raw`, and `from_raw` must only ever see a pointer that came from `into_raw`. Export a `_free` function for what you allocate, and wrap what C allocates in a type whose `Drop` calls C's own free.

### Prefer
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
# // SAFETY: freed exactly once.
# unsafe { engine_free(engine_new()) };
```
> `Box::into_raw(` Hands the memory to C
> `drop(unsafe { Box::from_raw(engine) });` Takes it back, so Rust frees what Rust allocated

## FFI-07 Stop panics at the boundary
level: must
sources: anssi:FFI-NOPANIC, microsoft:M-PANIC-CONTINUATION

A panic that reaches the edge of an `extern "C"` function aborts the whole process, including the host program. If the host must survive, catch the panic there and return an error code. `catch_unwind` can't help when the crate is built with `panic = "abort"`.

### Prefer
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
# assert_eq!(mylib_work(4), 8);
# assert_eq!(mylib_work(-4), -1);
```
> `panic::catch_unwind` Turns a panic into a code that C understands

### Differs
ANSSI's 2020 PDF describes unwinding into C as undefined behaviour. Since Rust 1.81 it's an abort instead, which is safe but still takes the host down.
