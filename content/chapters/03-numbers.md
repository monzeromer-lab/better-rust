# Numbers and indexing
slug: numbers
lead: Safe Rust still lets arithmetic wrap and indexing panic. Choose the behaviour instead of inheriting it.
group: correct

## NUM-01 Say what happens on overflow
level: must
optional: clippy::arithmetic_side_effects
sources: anssi:LANG-ARITH, scrc:gui_dCquvqE1csI3, google:reporting-errors
related: NUM-02, NUM-05

By default `+` panics in a debug build and wraps silently in a release build, so your tests and your users see different programs. Where a value can reach the limit, pick the behaviour by name: `checked_`, `saturating_`, `wrapping_` or `overflowing_`.

### Avoid
```rust,no_run
fn total(price_cents: u32, quantity: u32) -> u32 {
    price_cents * quantity
}
```
> `price_cents * quantity` Wraps to a small total in release builds by default

### Prefer
```rust
fn total(price_cents: u32, quantity: u32) -> Option<u32> {
    price_cents.checked_mul(quantity)
}
# assert_eq!(total(250, 4), Some(1000));
# assert_eq!(total(u32::MAX, 2), None);
```
> `checked_mul` Returns None when the total doesn't fit

## NUM-02 Turn overflow checks on in release builds
level: should
sources: anssi:LANG-ARITH, anssi:DENV-CARGO-OPTS

This catches the overflows nobody thought about: the program stops rather than carrying on with a wrong number. Leave `overflow-checks` and `debug-assertions` at their defaults in the `dev` and `test` profiles. If a hot loop pays too much for the check, use `wrapping_` there.

### Prefer
```toml
[profile.release]
overflow-checks = true
```
> `overflow-checks = true` Off by default in release builds

### Note
ANSSI documents this setting but doesn't require it. Recommending it for every release build is this guide's judgement.

## NUM-03 Convert with `From` and `TryFrom`, not `as`
level: should
enforce: clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_lossless
sources: scrc:gui_ADHABsmK9FXz, api:C-CONV-TRAITS

`as` never fails. It truncates, changes sign or rounds without a word. `From` compiles only when no value can be lost, and `TryFrom` makes you handle the case where one can.

### Avoid
```rust
let len: usize = 70_000;
let header = len as u16;
assert_eq!(header, 4_464);
```
> `len as u16` Silently drops the high bits

### Prefer
```rust
let len: usize = 70_000;
let header = u16::try_from(len);
assert!(header.is_err());
```
> `try_from` Fails when the value doesn't fit

## NUM-04 Use `get` or iterators instead of unchecked indexing
level: should
optional: clippy::indexing_slicing, clippy::string_slice
sources: anssi:LANG-ARRINDEXING

`v[i]` panics when `i` is out of range, and slicing a `str` panics inside a multi-byte character. If the index comes from input, use `get` and handle `None`. If you're walking the whole collection, iterate.

### Avoid
```rust,should_panic
fn field(row: &[&str], column: usize) -> String {
    row[column].to_owned()
}
# field(&["a"], 4);
```
> `row[column]` Panics on a short row

### Prefer
```rust
fn field<'a>(row: &[&'a str], column: usize) -> Option<&'a str> {
    row.get(column).copied()
}
# assert_eq!(field(&["a"], 4), None);
# assert_eq!(field(&["a"], 0), Some("a"));
```
> `row.get(column)` A short row gives None

### Except
Plain indexing is fine when the bound has just been checked, in the same function.

## NUM-05 Rule out a bad divisor before you divide
level: should
optional: clippy::arithmetic_side_effects
sources: scrc:gui_kMbiWbn8Z6g5, anssi:LANG-LIMIT-PANIC, microsoft:M-STRONG-TYPES

Integer `/` and `%` panic on a zero divisor. With signed numbers, dividing the smallest value by -1 panics too, even in a release build, because the answer doesn't fit. `checked_div` handles both. For unsigned numbers you can take a `NonZero` type instead, so the check happens once, where the value enters the program.

### Prefer
```rust
use std::num::NonZeroU32;

fn pages(items: u32, per_page: NonZeroU32) -> u32 {
    items.div_ceil(per_page.get())
}
# assert_eq!(pages(101, NonZeroU32::new(50).unwrap()), 3);
```
> `per_page: NonZeroU32` Zero can't be passed, so the division can't panic

### Differs
Microsoft prefers plain numbers at public API boundaries and advises against `NonZero` there. Keep `NonZero` for internal code, and use `checked_div` in a public API.
