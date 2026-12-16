# UNS-04 Wrap unsafe code in a safe API that can't be misused

Level: Must

If any sequence of safe calls can reach undefined behaviour, the API is unsound, however unlikely the sequence. Keep the fields that uphold the invariant private, and remember that every function in the module can break it. When you can't make the API safe, mark it `unsafe` and document why.

Avoid:

```rust
/// Callers can set `len` past the end of `data`, then call `last`.
pub struct Stack {
    pub data: [u8; 16],
    pub len: usize,
}

impl Stack {
    pub fn last(&self) -> u8 {
        unsafe { *self.data.get_unchecked(self.len - 1) }
    }
}
```

- `pub len: usize,`: Anyone can set this to 200 from safe code
- `get_unchecked(self.len - 1)`: Then this reads memory that isn't ours

Prefer:

```rust
pub struct Stack {
    data: [u8; 16],
    len: usize, // Invariant: len <= data.len()
}

impl Stack {
    pub fn push(&mut self, byte: u8) -> Result<(), u8> {
        let slot = self.data.get_mut(self.len).ok_or(byte)?;
        *slot = byte;
        self.len += 1;
        Ok(())
    }

    pub fn last(&self) -> Option<u8> {
        self.data[..self.len].last().copied()
    }
}
```

- `len: usize, // Invariant: len <= data.len()`: Private, so only this module can break it
- `.last().copied()`: Safe code turned out to be enough

See also:
- API-02 Check once, in the constructor
- FFI-01 Split bindings from the safe wrapper

Sources:
- ANSSI LANG-UNSAFE-ENCP: [Encapsulation of unsafe features](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE-ENCP)
- Microsoft M-UNSOUND: [All code must be sound](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSOUND)
- Google: [Unsafe code](https://google.github.io/styleguide/rustguide.html#unsafe-code)
- Fuchsia (Google): [Unsafe code in Rust](https://fuchsia.googlesource.com/fuchsia/+/master/docs/development/languages/rust/unsafe.md)
