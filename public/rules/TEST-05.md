# TEST-05 Keep test helpers out of production builds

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
