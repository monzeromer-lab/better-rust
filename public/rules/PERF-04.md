# PERF-04 Keep logging out of hot loops

Level: Should
Can be checked by, but off in the setup file: `clippy::print_stdout`

Formatting a message costs something even when nobody reads it. Log once per request or batch rather than once per item, pass values as fields rather than building a string, and don't leave `println!` in a library.

Avoid:

```rust
fn send_all(messages: &[String]) {
    for message in messages {
        println!("{}", format!("sending {message}"));
    }
}
```

- `println!`: One line per message, whether or not anyone wants it
- `format!("sending {message}")`: Allocates a string on every turn

Prefer:

```rust
fn send_all(messages: &[String]) {
    tracing::info!(count = messages.len(), "sending batch");
    for message in messages {
        // … send it …
    }
}
```

- `count = messages.len()`: A field you can search on, and one event per batch

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs

Sources:
- Microsoft M-LOG-OVERHEAD: [Library telemetry does not tank performance](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-LOG-OVERHEAD)
- Microsoft M-LOG-STRUCTURED: [Use structured logging with message templates](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LOG-STRUCTURED)
- Microsoft M-LOG-NOT-PRINT: [Production code uses telemetry, not println](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-LOG-NOT-PRINT)
