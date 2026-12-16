# TEST-04 Fuzz anything that parses untrusted bytes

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
