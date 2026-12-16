# NUM-03 Convert with `From` and `TryFrom`, not `as`

Level: Should
Checked by: `clippy::cast_possible_truncation`, `clippy::cast_sign_loss`, `clippy::cast_lossless`

`as` never fails. It truncates, changes sign or rounds without a word. `From` compiles only when no value can be lost, and `TryFrom` makes you handle the case where one can.

Avoid:

```rust
let len: usize = 70_000;
let header = len as u16;
assert_eq!(header, 4_464);
```

- `len as u16`: Silently drops the high bits

Prefer:

```rust
let len: usize = 70_000;
let header = u16::try_from(len);
assert!(header.is_err());
```

- `try_from`: Fails when the value doesn't fit

Sources:
- Safety-Critical Rust Consortium gui_ADHABsmK9FXz: [The 'as' operator should not be used with numeric operands](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/expressions/gui_ADHABsmK9FXz.html)
- Rust project C-CONV-TRAITS: [Conversions use the standard traits From, AsRef, AsMut](https://rust-lang.github.io/api-guidelines/interoperability.html#conversions-use-the-standard-traits-from-asref-asmut-c-conv-traits)
