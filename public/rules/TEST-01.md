# TEST-01 Test through the public API

Level: Should

Tests in `tests/` can only see what your users see, so they survive refactoring. When a test could be written as either a unit or an integration test, choose the integration test.

Prefer:

```rust
// tests/round_trip.rs
use parser::{parse, print};

#[test]
fn printing_then_parsing_gives_the_same_value() {
    let original = parse("a = 1").unwrap();
    assert_eq!(parse(&print(&original)).unwrap(), original);
}
```

- `use parser::{parse, print};`: Sees only what your users see

Exceptions: Keep unit tests for private logic that's hard to reach from outside.

Sources:
- Microsoft M-INTEGRATION-TESTS: [Integration tests live under `tests/`](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-INTEGRATION-TESTS)
- NIST PW.8.2: [Scope, design and perform the testing, and record the results](https://csrc.nist.gov/pubs/sp/800/218/final)
