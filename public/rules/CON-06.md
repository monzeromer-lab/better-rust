# CON-06 Let the application own threads and global state

Level: Should

A library that starts its own threads or keeps its own globals takes decisions that belong to the program. Globals also surprise you when two versions of a crate end up in one build, because each version gets its own copy. Pass state in, and let the caller choose where the work runs.

Avoid:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

static REQUESTS: AtomicU64 = AtomicU64::new(0);

pub fn record() {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
}
```

- `static REQUESTS`: Two users of this crate in one program share one count

Prefer:

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct Metrics {
    requests: AtomicU64,
}

impl Metrics {
    pub fn record(&self) {
        self.requests.fetch_add(1, Ordering::Relaxed);
    }
}
```

- `&self`: The application decides how many there are

Exceptions: A `static` is fine when a second copy of it would do no harm, such as a cache that only saves time.

Where sources differ: The thread rule cited here is for Chromium, which uses its own task system. Applying it to every library is this guide's judgement.

Sources:
- Google: [Don’t start new threads through the Rust standard library](https://google.github.io/styleguide/rustguide.html#dont-start-new-threads-through-the-rust-standard-library-chrome)
- Microsoft M-AVOID-STATICS: [Avoid statics](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-AVOID-STATICS)
