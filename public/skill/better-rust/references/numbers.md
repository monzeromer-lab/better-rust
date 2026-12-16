# Numbers and indexing

Safe Rust still lets arithmetic wrap and indexing panic. Choose the behaviour instead of inheriting it.

## NUM-01 Say what happens on overflow

Level: Must
Can be checked by, but off in the setup file: `clippy::arithmetic_side_effects`

By default `+` panics in a debug build and wraps silently in a release build, so your tests and your users see different programs. Where a value can reach the limit, pick the behaviour by name: `checked_`, `saturating_`, `wrapping_` or `overflowing_`.

Avoid:

```rust
fn total(price_cents: u32, quantity: u32) -> u32 {
    price_cents * quantity
}
```

- `price_cents * quantity`: Wraps to a small total in release builds by default

Prefer:

```rust
fn total(price_cents: u32, quantity: u32) -> Option<u32> {
    price_cents.checked_mul(quantity)
}
```

- `checked_mul`: Returns None when the total doesn't fit

See also:
- NUM-02 Turn overflow checks on in release builds
- NUM-05 Rule out a bad divisor before you divide

Sources:
- ANSSI LANG-ARITH: [Use appropriate arithmetic operations regarding potential overflows](https://anssi-fr.github.io/rust-guide/integer.html#LANG-ARITH)
- Safety-Critical Rust Consortium gui_dCquvqE1csI3: [Ensure that integer operations do not result in arithmetic overflow](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/expressions/gui_dCquvqE1csI3.html)
- Google: [Reporting errors](https://google.github.io/styleguide/rustguide.html#reporting-errors)

## NUM-02 Turn overflow checks on in release builds

Level: Should

This catches the overflows nobody thought about: the program stops rather than carrying on with a wrong number. Leave `overflow-checks` and `debug-assertions` at their defaults in the `dev` and `test` profiles. If a hot loop pays too much for the check, use `wrapping_` there.

Prefer:

```toml
[profile.release]
overflow-checks = true
```

- `overflow-checks = true`: Off by default in release builds

Note: ANSSI documents this setting but doesn't require it. Recommending it for every release build is this guide's judgement.

See also:
- NUM-01 Say what happens on overflow

Sources:
- ANSSI LANG-ARITH: [Use appropriate arithmetic operations regarding potential overflows](https://anssi-fr.github.io/rust-guide/integer.html#LANG-ARITH)
- ANSSI DENV-CARGO-OPTS: [Keep default values for critical variables in cargo profiles](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-OPTS)

## NUM-03 Convert with `From` and `TryFrom`, not `as`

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

## NUM-04 Use `get` or iterators instead of unchecked indexing

Level: Should
Can be checked by, but off in the setup file: `clippy::indexing_slicing`, `clippy::string_slice`

`v[i]` panics when `i` is out of range, and slicing a `str` panics inside a multi-byte character. If the index comes from input, use `get` and handle `None`. If you're walking the whole collection, iterate.

Avoid:

```rust
fn field(row: &[&str], column: usize) -> String {
    row[column].to_owned()
}
```

- `row[column]`: Panics on a short row

Prefer:

```rust
fn field<'a>(row: &[&'a str], column: usize) -> Option<&'a str> {
    row.get(column).copied()
}
```

- `row.get(column)`: A short row gives None

Exceptions: Plain indexing is fine when the bound has just been checked, in the same function.

Sources:
- ANSSI LANG-ARRINDEXING: [Test properly array indexing or use the get method](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ARRINDEXING)

## NUM-05 Rule out a bad divisor before you divide

Level: Should
Can be checked by, but off in the setup file: `clippy::arithmetic_side_effects`

Integer `/` and `%` panic on a zero divisor. With signed numbers, dividing the smallest value by -1 panics too, even in a release build, because the answer doesn't fit. `checked_div` handles both. For unsigned numbers you can take a `NonZero` type instead, so the check happens once, where the value enters the program.

Prefer:

```rust
use std::num::NonZeroU32;

fn pages(items: u32, per_page: NonZeroU32) -> u32 {
    items.div_ceil(per_page.get())
}
```

- `per_page: NonZeroU32`: Zero can't be passed, so the division can't panic

Where sources differ: Microsoft prefers plain numbers at public API boundaries and advises against `NonZero` there. Keep `NonZero` for internal code, and use `checked_div` in a public API.

See also:
- NUM-01 Say what happens on overflow

Sources:
- Safety-Critical Rust Consortium gui_kMbiWbn8Z6g5: [Do not divide by 0](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/expressions/gui_kMbiWbn8Z6g5.html)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)
- Microsoft M-STRONG-TYPES: [Use the proper type family](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-STRONG-TYPES)

