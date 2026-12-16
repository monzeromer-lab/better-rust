# DOC-01 Follow Rust's naming conventions exactly

Level: Should
Checked by: `nonstandard_style`, `clippy::wrong_self_convention`

Names carry meaning here. `as_` is free, `to_` costs something, and `into_` consumes the value. Getters have no `get_` prefix. Readers rely on this without checking, so a name that breaks the pattern misleads them.

Avoid:

```rust
impl User {
    fn get_name(&self) -> &str { &self.name }
    fn to_name(self) -> String { self.name }
}
```

- `get_name`: Rust getters have no get_
- `to_name(self)`: "to_" promises a conversion that leaves the original alone

Prefer:

```rust
impl User {
    fn name(&self) -> &str { &self.name }
    fn into_name(self) -> String { self.name }
}
```

- `into_name(self)`: "into_" says the value is used up

Sources:
- ANSSI LANG-NAMING: [Respect naming conventions](https://anssi-fr.github.io/rust-guide/naming.html#LANG-NAMING)
- Rust project C-CASE: [Casing conforms to RFC 430](https://rust-lang.github.io/api-guidelines/naming.html#casing-conforms-to-rfc-430-c-case)
- Rust project C-CONV: [Ad-hoc conversions follow as_, to_, into_ conventions](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv)
- Rust project C-GETTER: [Getter names follow Rust convention](https://rust-lang.github.io/api-guidelines/naming.html#getter-names-follow-rust-convention-c-getter)
- Google: [Naming methods](https://google.github.io/styleguide/rustguide.html#naming-methods)
