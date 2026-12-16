# Testing
slug: testing
lead: The compiler proves that your types fit. Tests show that the behaviour is right.
group: healthy

## TEST-01 Test through the public API
level: should
sources: microsoft:M-INTEGRATION-TESTS, nist:PW.8.2

Tests in `tests/` can only see what your users see, so they survive refactoring. When a test could be written as either a unit or an integration test, choose the integration test.

### Prefer
```rust,ignore
// tests/round_trip.rs
use parser::{parse, print};

#[test]
fn printing_then_parsing_gives_the_same_value() {
    let original = parse("a = 1").unwrap();
    assert_eq!(parse(&print(&original)).unwrap(), original);
}
```
> `use parser::{parse, print};` Sees only what your users see

### Except
Keep unit tests for private logic that's hard to reach from outside.

## TEST-02 Test properties, not copies of the code
level: should
sources: microsoft:M-TAUTOLOGICAL-TESTS
related: AI-03

A test that repeats a constant, or recomputes the answer the same way, passes when both are wrong. Check something that must hold whatever the implementation: a round trip, an order, a total. The `proptest` crate tries such a property on many random values, and shrinks a failing one to its simplest form. Agents often write tests that only repeat the code, so look for them in review.

### Avoid
```rust
const RETRY_MS: [u64; 4] = [100, 200, 400, 800];

assert_eq!(RETRY_MS, [100, 200, 400, 800]);
```
> `assert_eq!(RETRY_MS` Fails whenever you change the list, and never finds a bug

### Prefer
```rust
const RETRY_MS: [u64; 4] = [100, 200, 400, 800];

assert!(RETRY_MS.is_sorted_by(|a, b| a < b), "each wait is longer than the last");
assert!(RETRY_MS.iter().sum::<u64>() < 5_000, "gives up within five seconds");
```
> `is_sorted_by` What has to stay true, whatever the numbers are

## TEST-03 Make time, files and the network replaceable
level: should
optional: clippy::disallowed_methods
sources: microsoft:M-MOCKABLE-SYSCALLS, microsoft:M-IMPL-IO
related: API-07

You can't test a timeout by waiting for it. Take `impl Read` rather than a path, and an instant rather than calling `now()` inside. The logic becomes a plain function, and the I/O sits at the edge. The lint works from a list you write in `clippy.toml`. The Setup page has a first entry.

### Avoid
```rust,no_run
use std::fs;

fn count_errors() -> usize {
    let log = fs::read_to_string("/var/log/app.log").unwrap_or_default();
    log.lines().filter(|l| l.contains("ERROR")).count()
}
```
> `"/var/log/app.log"` The test needs this file on this machine
> `.unwrap_or_default()` A missing file looks like no errors

### Prefer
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
> `log: impl BufRead` A file in production, a few bytes in a test

## TEST-04 Fuzz anything that parses untrusted bytes
level: should
enforce: cargo +nightly fuzz run parse
sources: nist:PW.8.2, aws:kani
related: SEC-04

Nobody thinks of every malformed input, and a fuzzer doesn't need to. In safe Rust it finds panics, hangs and runaway memory. Keep each input that crashed as a regression test. For a small, critical function, a Kani proof can cover every input up to a bound: in Firecracker it found five bugs in the rate limiter and one in the VirtIO code.

### Prefer
```rust,ignore
// fuzz/fuzz_targets/parse.rs
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Any result is fine. A panic is a bug.
    let _ = parser::parse_bytes(data);
});
```
> `let _ = parser::parse_bytes(data);` The fuzzer changes the bytes until this panics

## TEST-05 Keep test helpers out of production builds
level: should
sources: microsoft:M-TEST-UTIL

Mocks and "skip the check" switches mustn't be reachable in a release. Put them behind one feature named `test-util` that only `[dev-dependencies]` turn on.

### Prefer
```toml
[features]
test-util = []

[dev-dependencies]
bank = { path = ".", features = ["test-util"] }
```
> `features = ["test-util"]` On for your own tests, and off for everyone who uses the crate
