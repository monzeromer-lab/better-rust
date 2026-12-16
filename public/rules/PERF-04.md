# PERF-04 Keep logging out of hot loops

Level: Should

Formatting a message costs something even when nobody reads it. Log once per request or batch rather than once per item, pass values as fields rather than building a string, and don't leave `println!` in a library.

Sources:
- Microsoft M-LOG-OVERHEAD: [Library telemetry does not tank performance](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-LOG-OVERHEAD)
- Microsoft M-LOG-STRUCTURED: [Use structured logging with message templates](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LOG-STRUCTURED)
- Microsoft M-LOG-NOT-PRINT: [Production code uses telemetry, not println](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-LOG-NOT-PRINT)
