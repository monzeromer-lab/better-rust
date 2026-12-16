# Concurrency and async

The compiler rules out data races. Deadlocks, stalled executors and unbounded queues are still yours to prevent.

## CON-01 Never use data behind a poisoned lock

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

## CON-02 Don't hold a lock across `.await`

Level: Must
Checked by: `clippy::await_holding_lock`, `clippy::await_holding_refcell_ref`

A task can be paused at `.await` for a long time. If it's holding a `std::sync::Mutex`, other tasks block their threads waiting for it, and the runtime can deadlock. Take what you need, release the lock, then await.

Avoid:

```rust
async fn report(count: &Mutex<u32>) {
    let guard = count.lock().unwrap();
    send(*guard).await;
}
```

- `let guard`: Still locked while the send below waits

Prefer:

```rust
async fn report(count: &Mutex<u32>) {
    let current = *count.lock().expect("counter lock poisoned");
    send(current).await;
}
```

- `*count.lock()`: Copies the number out, and unlocks at the end of this line

Sources:
- Clippy await_holding_lock: [Holding a lock across an await point](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_lock)
- Tokio: [Which kind of mutex should you use?](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)

## CON-03 Keep blocking work off the async runtime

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
async fn load() -> std::io::Result<String> {
    tokio::task::spawn_blocking(|| std::fs::read_to_string("big.json"))
        .await
        .expect("the read task does not panic and is never aborted")
}
```

- `spawn_blocking`: Moves the wait to a thread that's meant for it

Sources:
- Tokio: [spawn_blocking](https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html)
- Microsoft M-YIELD-POINTS: [Long-running tasks should have yield points](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-YIELD-POINTS)

## CON-04 Make public types and futures `Send`

Level: Should
Checked by: `clippy::future_not_send`

Multi-threaded runtimes move tasks between threads, so one `!Send` type makes a whole call chain unusable there. It's easy to lose `Send` by accident, for example by holding an `Rc` across an `.await`. A one-line check at compile time catches it.

Prefer:

```rust
pub struct Client {
    base: String,
}

const fn assert_send<T: Send>() {}
const _: () = assert_send::<Client>();
```

- `assert_send::<Client>()`: Add an Rc to Client and the build fails here

Sources:
- Microsoft M-TYPES-SEND: [Types are Send](https://microsoft.github.io/rust-guidelines/guidelines/libs/interop/index.html#M-TYPES-SEND)
- Rust project C-SEND-SYNC: [Types are Send and Sync where possible](https://rust-lang.github.io/api-guidelines/interoperability.html#types-are-send-and-sync-where-possible-c-send-sync)

## CON-05 Bound every queue

Level: Should

An unbounded channel turns a slow consumer into an out-of-memory crash. A bounded one makes the producer wait or shed load, and you choose which. Pick the size on purpose and write down why.

Avoid:

```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel::<Vec<u8>>();
```

- `mpsc::channel`: Grows until memory runs out if the reader is slow

Prefer:

```rust
use std::sync::mpsc;

/// About one second of traffic at peak. Beyond that we drop, not wait.
const QUEUE: usize = 1_024;

let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(QUEUE);
if tx.try_send(vec![1]).is_err() {
    eprintln!("queue full, packet dropped");
}
```

- `(QUEUE)`: The limit, and above it the reason for it
- `.is_err()`: Full is a case you've decided about

Sources:
- Tokio: [mpsc: bounded and unbounded channels](https://docs.rs/tokio/latest/tokio/sync/mpsc/index.html)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)

## CON-06 Let the application own threads and global state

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

Sources:
- Google: [Don’t start new threads through the Rust standard library](https://google.github.io/styleguide/rustguide.html#dont-start-new-threads-through-the-rust-standard-library-chrome)
- Microsoft M-AVOID-STATICS: [Avoid statics](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-AVOID-STATICS)

