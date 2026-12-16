# FFI-07 Stop panics at the boundary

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
