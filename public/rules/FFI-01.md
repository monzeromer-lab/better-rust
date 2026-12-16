# FFI-01 Split bindings from the safe wrapper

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
