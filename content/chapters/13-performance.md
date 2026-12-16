# Performance
slug: performance
lead: Measure first. When something is slow, allocation is often the cause.
group: healthy

## PERF-01 Measure before you optimise
level: should
sources: microsoft:M-HOTPATH, microsoft:M-UNSAFE

Guesses about speed are often wrong, and optimised code is harder to read. Find the hot path with a profiler, write a benchmark for it, then change it. This matters most before you write `unsafe` for speed, because then you're trading safety for a number you need to have seen.

### Prefer
```bash
cargo bench
cargo flamegraph --bench parse
```
> `cargo bench` How fast is it?
> `cargo flamegraph` Where does the time go?

## PERF-02 Reserve space when you know the size
level: should
sources: microsoft:M-INITIAL-CAPACITY, microsoft:M-MEM-REUSE
related: SEC-04

A growing `Vec` reallocates and copies itself several times. `collect()` uses the iterator's size hint and reserves for you. Otherwise use `with_capacity`. In a loop, clear and reuse one buffer rather than creating a new one each time.

### Avoid
```rust
let mut squares = Vec::new();
for n in 0..1_000u64 {
    squares.push(n * n);
}
# assert_eq!(squares.len(), 1_000);
```
> `Vec::new()` Has to grow several times on the way to 1,000

### Prefer
```rust
let squares: Vec<u64> = (0..1_000).map(|n| n * n).collect();
# assert_eq!(squares.len(), 1_000);
```
> `.collect()` Asks the range for its length and reserves once

### Note
Never reserve an amount that comes straight from untrusted input (see SEC-04).

## PERF-03 Choose clear iteration over clever chains
level: should
sources: google:dont-use-iterator-combinator-chains-when-direct-iteration-is-clearer

Iterator chains and loops compile to much the same code, so choose whichever reads better. A short `filter` and `map` is clear. Once a chain needs `fold` with a tuple, or several nested closures, write the loop.

### Avoid
```rust
let (min, max) = [3, 1, 2].iter().fold((i32::MAX, i32::MIN), |(lo, hi), &n| (lo.min(n), hi.max(n)));
# assert_eq!((min, max), (1, 3));
```
> `(lo.min(n), hi.max(n))` Two results in one tuple, and you have to unpack it in your head

### Prefer
```rust
let (mut min, mut max) = (i32::MAX, i32::MIN);
for n in [3, 1, 2] {
    min = min.min(n);
    max = max.max(n);
}
# assert_eq!((min, max), (1, 3));
```
> `for n in [3, 1, 2]` Reads in the order it runs

## PERF-04 Keep logging out of hot loops
level: should
optional: clippy::print_stdout
sources: microsoft:M-LOG-OVERHEAD, microsoft:M-LOG-STRUCTURED, microsoft:M-LOG-NOT-PRINT

Formatting a message costs something even when nobody reads it. Log once per request or batch rather than once per item, pass values as fields rather than building a string, and don't leave `println!` in a library.

### Avoid
```rust
fn send_all(messages: &[String]) {
    for message in messages {
        println!("{}", format!("sending {message}"));
    }
}
# send_all(&["a".into()]);
```
> `println!` One line per message, whether or not anyone wants it
> `format!("sending {message}")` Allocates a string on every turn

### Prefer
```rust
fn send_all(messages: &[String]) {
    tracing::info!(count = messages.len(), "sending batch");
    for message in messages {
        // … send it …
    }
}
# send_all(&["a".into()]);
```
> `count = messages.len()` A field you can search on, and one event per batch
