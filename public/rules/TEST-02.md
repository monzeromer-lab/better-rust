# TEST-02 Test properties, not copies of the code

Level: Should

A test that repeats a constant, or recomputes the answer the same way, passes when both are wrong. Check something that must hold whatever the implementation: a round trip, an order, a total. The `proptest` crate tries such a property on many random values, and shrinks a failing one to its simplest form. Agents often write tests that only repeat the code, so look for them in review.

Avoid:

```rust
const RETRY_MS: [u64; 4] = [100, 200, 400, 800];

assert_eq!(RETRY_MS, [100, 200, 400, 800]);
```

- `assert_eq!(RETRY_MS`: Fails whenever you change the list, and never finds a bug

Prefer:

```rust
const RETRY_MS: [u64; 4] = [100, 200, 400, 800];

assert!(RETRY_MS.is_sorted_by(|a, b| a < b), "each wait is longer than the last");
assert!(RETRY_MS.iter().sum::<u64>() < 5_000, "gives up within five seconds");
```

- `is_sorted_by`: What has to stay true, whatever the numbers are

See also:
- AI-03 Review generated code as if a stranger sent it

Sources:
- Microsoft M-TAUTOLOGICAL-TESTS: [Tests do not assert ground truth](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-TAUTOLOGICAL-TESTS)
