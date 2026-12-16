# PERF-01 Measure before you optimise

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
