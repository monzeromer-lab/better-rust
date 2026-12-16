# UNS-06 Run Miri on all unsafe code

Level: Must
Checked by: `cargo +nightly miri test`

Undefined behaviour can pass every ordinary test and break with the next compiler. Miri runs your tests in an interpreter that detects many kinds of it. It only sees the paths your tests take, so test the edges too, including closures that panic and badly behaved trait implementations. For critical code, AWS uses the Kani model checker to prove properties across all inputs within a bound.

Prefer:

```bash
rustup +nightly component add miri
cargo +nightly miri test
```

- `miri test`: Runs your tests in an interpreter that reports undefined behaviour

Note: Miri needs a nightly toolchain. Use it for checking only, and keep building releases with stable. It can't run most foreign code, so test calls into C with AddressSanitizer as well.

Sources:
- Microsoft M-UNSAFE: [Unsafe needs reason, should be avoided](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE)
- Amazon Web Services: [How open source projects are using Kani](https://aws.amazon.com/blogs/opensource/how-open-source-projects-are-using-kani-to-write-better-software-in-rust/)
- ANSSI UNSAFE-NOUB: [No Undefined Behavior](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#UNSAFE-NOUB)
