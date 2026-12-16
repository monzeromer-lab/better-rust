# CON-01 Don't carry on with data behind a poisoned lock

Level: Should

A poisoned `Mutex` means a thread panicked while holding it, so the data may be half-written. Don't recover it with `into_inner()`. Calling `expect` on the lock is the right response: one thread has already hit a bug, and this spreads the stop.

Avoid:

```rust
use std::sync::Mutex;

struct Stats { count: u64, total: u64 }

fn mean(stats: &Mutex<Stats>) -> Option<u64> {
    let stats = stats.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    stats.total.checked_div(stats.count)
}
```

- `poisoned.into_inner()`: The count may be one ahead of the total, so the mean is wrong

Prefer:

```rust
use std::sync::Mutex;

struct Stats { count: u64, total: u64 }

fn mean(stats: &Mutex<Stats>) -> Option<u64> {
    let stats = stats.lock().expect("a thread panicked while updating the stats");
    stats.total.checked_div(stats.count)
}
```

- `.expect("a thread panicked while updating the stats")`: Stops here, and says why

Exceptions: You may recover if you first replace the data, or check that it's consistent. Then call `clear_poison`.

Where sources differ: Google says never to reach inside a poisoned lock. The standard library documents recovery for data you have replaced or checked, and that's the exception allowed here.

See also:
- ERR-03 Panic on bugs, not on bad input

Sources:
- Google: [Handling poison](https://google.github.io/styleguide/rustguide.html#handling-poison)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)
- Rust standard library: [Mutex: poisoning](https://doc.rust-lang.org/std/sync/struct.Mutex.html#poisoning)
