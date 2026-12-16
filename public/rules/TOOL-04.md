# TOOL-04 Silence a lint with `#[expect]` and a reason

Level: Should
Checked by: `clippy::allow_attributes`, `clippy::allow_attributes_without_reason`

`#[allow]` stays behind long after the problem has gone. `#[expect]` warns when the lint no longer fires, so it removes itself from your code.

Avoid:

```rust
#[allow(clippy::too_many_arguments)]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```

- `#[allow(`: Stays here long after the reason has gone

Prefer:

```rust
#[expect(clippy::too_many_arguments, reason = "mirrors the C function it wraps")]
fn draw(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}
```

- `#[expect(`: Warns you once it's no longer needed
- `reason =`: Saves the next reader from guessing

Exceptions: Keep `#[allow]` for macros and for code that only some targets compile, where the lint doesn't always fire.

Sources:
- Microsoft M-LINT-OVERRIDE-EXPECT: [Lint overrides should use `#[expect]`](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LINT-OVERRIDE-EXPECT)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
