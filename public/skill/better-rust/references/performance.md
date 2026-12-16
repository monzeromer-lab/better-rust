# Performance

Measure first. When something is slow, allocation is often the cause.

## PERF-01 Measure before you optimise

Level: Should

Guesses about speed are often wrong, and optimised code is harder to read. Find the hot path with a profiler, write a benchmark for it, then change it. This matters most before you write `unsafe` for speed, because then you're trading safety for a number you need to have seen.

Prefer:

```bash
cargo bench
cargo flamegraph --bench parse
```

- `cargo bench`: How fast is it?
- `cargo flamegraph`: Where does the time go?

Sources:
- Microsoft M-HOTPATH: [Identify, profile, optimize the hot path early](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-HOTPATH)
- Microsoft M-UNSAFE: [Unsafe needs reason, should be avoided](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE)

## PERF-02 Reserve space when you know the size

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

## PERF-03 Choose clear iteration over clever chains

Level: Should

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

## PERF-04 Keep logging out of hot loops

Level: Should
Can be checked by, but off in the setup file: `clippy::print_stdout`

Formatting a message costs something even when nobody reads it. Log once per request or batch rather than once per item, pass values as fields rather than building a string, and don't leave `println!` in a library.

Avoid:

```rust
fn send_all(messages: &[String]) {
    for message in messages {
        println!("{}", format!("sending {message}"));
    }
}
```

- `println!`: One line per message, whether or not anyone wants it
- `format!("sending {message}")`: Allocates a string on every turn

Prefer:

```rust
fn send_all(messages: &[String]) {
    tracing::info!(count = messages.len(), "sending batch");
    for message in messages {
        // … send it …
    }
}
```

- `count = messages.len()`: A field you can search on, and one event per batch

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs

Sources:
- Microsoft M-LOG-OVERHEAD: [Library telemetry does not tank performance](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-LOG-OVERHEAD)
- Microsoft M-LOG-STRUCTURED: [Use structured logging with message templates](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LOG-STRUCTURED)
- Microsoft M-LOG-NOT-PRINT: [Production code uses telemetry, not println](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-LOG-NOT-PRINT)

