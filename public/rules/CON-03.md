# CON-03 Keep blocking work off the async runtime

Level: Must

An async runtime runs many tasks on a few threads. One long computation or blocking call stalls everything else on that thread. Send blocking I/O to `spawn_blocking`, and have long CPU loops yield. Microsoft suggests a yield point about every 10 to 100 microseconds of CPU work.

Avoid:

```rust
async fn load() -> std::io::Result<String> {
    std::fs::read_to_string("big.json")
}
```

- `std::fs::read_to_string`: Every other task on this thread waits for the disk

Prefer:

```rust
use std::{fs, io};

async fn load() -> io::Result<String> {
    tokio::task::spawn_blocking(|| fs::read_to_string("big.json"))
        .await
        .map_err(io::Error::other)?
}
```

- `spawn_blocking`: Moves the wait to a thread that's meant for it
- `.map_err(io::Error::other)?`: The task can panic, or be cancelled when the runtime shuts down

Note: For a whole file, `tokio::fs::read_to_string` does this for you.

Sources:
- Tokio: [spawn_blocking](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)
- Microsoft M-YIELD-POINTS: [Long-running tasks should have yield points](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-YIELD-POINTS)
