# TEST-03 Make time, files and the network replaceable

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
