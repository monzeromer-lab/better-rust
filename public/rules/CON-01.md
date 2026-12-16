# CON-01 Never use data behind a poisoned lock

Level: Must

A poisoned `Mutex` means a thread panicked while holding it, so the data may be half-written. Don't recover it with `into_inner()`. Calling `expect` on the lock is the right response: one thread has already hit a bug, and this spreads the stop.

Avoid:

```rust
use std::sync::Mutex;

let total = Mutex::new(0);
let guard = total.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
```

- `poisoned.into_inner()`: Carries on with a total that may be half updated

Prefer:

```rust
use std::sync::Mutex;

let total = Mutex::new(0);
let guard = total.lock().expect("another thread panicked while updating the total");
```

- `.expect("another thread panicked while updating the total")`: Stops here, and says why

Sources:
- Google: [Handling poison](https://google.github.io/styleguide/rustguide.html#handling-poison)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)
