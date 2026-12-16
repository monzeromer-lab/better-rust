# ERR-02 Never `unwrap` data that came from outside the process

Level: Must
Checked by: `clippy::unwrap_used`

Config files, database rows and feature files count as outside data even when your own systems write them. On 18 November 2025 a generated file at Cloudflare exceeded a hard-coded limit, an `unwrap()` on the resulting `Err` panicked, and a large part of its network returned 5xx errors. Decide what the program does with bad input: reject it and keep the last good value, or fail with a message.

Avoid:

```rust
const MAX_FEATURES: usize = 200;

fn load(names: &[String]) -> Vec<String> {
    let checked: Result<_, String> = if names.len() > MAX_FEATURES {
        Err("too many features".into())
    } else {
        Ok(names.to_vec())
    };
    checked.unwrap()
}
```

- `checked.unwrap()`: One name over the limit and the whole process stops

Prefer:

```rust
const MAX_FEATURES: usize = 200;

struct Features {
    active: Vec<String>,
}

impl Features {
    /// Replaces the active set, or keeps the old one if the new set is too large.
    fn reload(&mut self, names: Vec<String>) -> Result<(), String> {
        if names.len() > MAX_FEATURES {
            return Err(format!("{} features, limit is {MAX_FEATURES}", names.len()));
        }
        self.active = names;
        Ok(())
    }
}
```

- `return Err(format!("{} features, limit is {MAX_FEATURES}", names.len()));`: The caller hears what was wrong
- `self.active = names;`: Replaced only once the new set has passed

Note: The error is a `String` to keep the example short. ERR-05 shows what a library should return.

See also:
- ERR-01 Return `Result` for anything that can fail at runtime
- SEC-04 Put a limit on everything you read

Sources:
- Cloudflare: [Cloudflare outage on November 18, 2025](https://blog.cloudflare.com/18-november-2025-outage/)
- ANSSI LANG-LIMIT-PANIC-SRC: [Limit use of panic-ing functions](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC-SRC)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)
