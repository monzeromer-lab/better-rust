# NUM-01 Say what happens on overflow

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
