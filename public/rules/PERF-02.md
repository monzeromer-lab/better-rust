# PERF-02 Reserve space when you know the size

Level: Should

A growing `Vec` reallocates and copies itself several times. `collect()` uses the iterator's size hint and reserves for you. Otherwise use `with_capacity`. In a loop, clear and reuse one buffer rather than creating a new one each time.

Avoid:

```rust
let mut squares = Vec::new();
for n in 0..1_000u64 {
    squares.push(n * n);
}
```

- `Vec::new()`: Has to grow several times on the way to 1,000

Prefer:

```rust
let squares: Vec<u64> = (0..1_000).map(|n| n * n).collect();
```

- `.collect()`: Asks the range for its length and reserves once

Note: Never reserve an amount that comes straight from untrusted input (see SEC-04).

See also:
- SEC-04 Put a limit on everything you read

Sources:
- Microsoft M-INITIAL-CAPACITY: [Collections are created with sufficient initial capacity](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-INITIAL-CAPACITY)
- Microsoft M-MEM-REUSE: [Reuse allocations where possible](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-MEM-REUSE)
