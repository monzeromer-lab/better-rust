# NUM-05 Rule out a bad divisor before you divide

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
