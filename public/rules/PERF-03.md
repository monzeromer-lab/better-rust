# PERF-03 Choose clear iteration over clever chains

Level: Should
Checked by: `clippy::needless_range_loop`, `clippy::needless_collect`

Iterator chains and loops compile to much the same code, so choose whichever reads better. A short `filter` and `map` is clear. Once a chain needs `fold` with a tuple, or several nested closures, write the loop.

Avoid:

```rust
let (min, max) = [3, 1, 2].iter().fold((i32::MAX, i32::MIN), |(lo, hi), &n| (lo.min(n), hi.max(n)));
```

- `(lo.min(n), hi.max(n))`: Two results in one tuple, and you have to unpack it in your head

Prefer:

```rust
let (mut min, mut max) = (i32::MAX, i32::MIN);
for n in [3, 1, 2] {
    min = min.min(n);
    max = max.max(n);
}
```

- `for n in [3, 1, 2]`: Reads in the order it runs

Sources:
- Google: [Don’t use iterator combinator chains when direct iteration is clearer](https://google.github.io/styleguide/rustguide.html#dont-use-iterator-combinator-chains-when-direct-iteration-is-clearer)
