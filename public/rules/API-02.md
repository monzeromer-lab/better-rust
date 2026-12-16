# API-02 Check once, in the constructor

Level: Should

When a type has a rule, enforce it where the value is made and keep the field private. Everything after that point can trust the type and needn't check again. Offer `TryFrom` or `FromStr`, never an infallible `From` that could build an invalid value.

Prefer:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Month(u8);

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidMonth(pub u8);

impl TryFrom<u8> for Month {
    type Error = InvalidMonth;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1..=12 => Ok(Self(value)),
            other => Err(InvalidMonth(other)),
        }
    }
}
```

- `pub struct Month(u8);`: The field is private, so try_from is the only way in
- `1..=12 =>`: Checked here and nowhere else

Sources:
- Microsoft M-STRONG-TYPES-GUARD: [Newtypes guard their invariants](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-STRONG-TYPES-GUARD)
- Rust project C-VALIDATE: [Functions validate their arguments](https://rust-lang.github.io/api-guidelines/dependability.html#functions-validate-their-arguments-c-validate)
- Rust project C-STRUCT-PRIVATE: [Structs have private fields](https://rust-lang.github.io/api-guidelines/future-proofing.html#structs-have-private-fields-c-struct-private)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)
