# ERR-07 Don't use `catch_unwind` as error handling

Level: Must

A caught panic can leave half-updated state behind, and it isn't caught at all when the program is built with `panic = "abort"`.

Avoid:

```rust
let outcome = std::panic::catch_unwind(|| "x".parse::<u8>().unwrap());
let value = outcome.unwrap_or(0);
```

- `catch_unwind`: Still prints the panic, and can't catch it if the build aborts on panic

Prefer:

```rust
let value = "x".parse::<u8>().unwrap_or(0);
```

- `.unwrap_or(0)`: The same answer without a panic

Exceptions: There are two legitimate uses: stopping a panic at an `extern "C"` boundary (see FFI-07), and letting a server finish its other requests before it restarts.

See also:
- FFI-07 Stop panics at the boundary

Sources:
- Microsoft M-PANIC-CONTINUATION: [Panic continuation is last resort](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-CONTINUATION)
- Google: [Don’t call panic::catch_unwind](https://google.github.io/styleguide/rustguide.html#dont-call-paniccatch_unwind)
- ANSSI FFI-NOPANIC: [Handle panic! correctly in FFI](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-NOPANIC)
