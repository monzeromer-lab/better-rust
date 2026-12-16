# Testing

The compiler proves that your types fit. Tests show that the behaviour is right.

## TEST-01 Test through the public API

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

## TEST-02 Test properties, not copies of the code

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

## TEST-03 Make time, files and the network replaceable

Level: Should
Can be checked by, but off in the setup file: `clippy::disallowed_methods`

You can't test a timeout by waiting for it. Take `impl Read` rather than a path, and an instant rather than calling `now()` inside. The logic becomes a plain function, and the I/O sits at the edge. The lint works from a list you write in `clippy.toml`. The Setup page has a first entry.

Avoid:

```rust
use std::fs;

fn count_errors() -> usize {
    let log = fs::read_to_string("/var/log/app.log").unwrap_or_default();
    log.lines().filter(|l| l.contains("ERROR")).count()
}
```

- `"/var/log/app.log"`: The test needs this file on this machine
- `.unwrap_or_default()`: A missing file looks like no errors

Prefer:

```rust
use std::io::{self, BufRead};

fn count_errors(log: impl BufRead) -> io::Result<usize> {
    let mut errors = 0;
    for line in log.lines() {
        errors += usize::from(line?.contains("ERROR"));
    }
    Ok(errors)
}

assert_eq!(count_errors(&b"ok\nERROR disk\n"[..]).unwrap(), 1);
```

- `log: impl BufRead`: A file in production, a few bytes in a test

See also:
- API-07 Reach for concrete types, then generics, then `dyn`

Sources:
- Microsoft M-MOCKABLE-SYSCALLS: [I/O and system calls are mockable](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-MOCKABLE-SYSCALLS)
- Microsoft M-IMPL-IO: [Accept `impl 'IO'` where feasible ('sans IO')](https://microsoft.github.io/rust-guidelines/guidelines/libs/interop/index.html#M-IMPL-IO)

## TEST-04 Fuzz anything that parses untrusted bytes

Level: Should
Checked by: `cargo +nightly fuzz run parse`

Nobody thinks of every malformed input, and a fuzzer doesn't need to. In safe Rust it finds panics, hangs and runaway memory. Keep each input that crashed as a regression test. For a small, critical function, a Kani proof can cover every input up to a bound: in Firecracker it found five bugs in the rate limiter and one in the VirtIO code.

Prefer:

```rust
// fuzz/fuzz_targets/parse.rs
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Any result is fine. A panic is a bug.
    let _ = parser::parse_bytes(data);
});
```

- `let _ = parser::parse_bytes(data);`: The fuzzer changes the bytes until this panics

See also:
- SEC-04 Put a limit on everything you read

Sources:
- NIST PW.8.2: [Scope, design and perform the testing, and record the results](https://csrc.nist.gov/pubs/sp/800/218/final)
- Amazon Web Services: [How open source projects are using Kani](https://aws.amazon.com/blogs/opensource/how-open-source-projects-are-using-kani-to-write-better-software-in-rust/)

## TEST-05 Keep test helpers out of production builds

Level: Should

Mocks and "skip the check" switches mustn't be reachable in a release. Put them behind one feature named `test-util` that only `[dev-dependencies]` turn on.

Prefer:

```toml
[features]
test-util = []

[dev-dependencies]
bank = { path = ".", features = ["test-util"] }
```

- `features = ["test-util"]`: On for your own tests, and off for everyone who uses the crate

Sources:
- Microsoft M-TEST-UTIL: [Test utilities are feature gated](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-TEST-UTIL)

