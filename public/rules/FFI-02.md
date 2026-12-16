# FFI-02 Generate the bindings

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
