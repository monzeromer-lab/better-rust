# Concurrency and async
slug: concurrency
lead: The compiler rules out data races. Deadlocks, stalled executors and unbounded queues are still yours to prevent.
group: design

## CON-01 Never use data behind a poisoned lock
level: must
sources: google:handling-poison, microsoft:M-PANIC-IS-STOP

A poisoned `Mutex` means a thread panicked while holding it, so the data may be half-written. Don't recover it with `into_inner()`. Calling `expect` on the lock is the right response: one thread has already hit a bug, and this spreads the stop.

### Avoid
```rust
use std::sync::Mutex;

let total = Mutex::new(0);
let guard = total.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
# assert_eq!(*guard, 0);
```
> `poisoned.into_inner()` Carries on with a total that may be half updated

### Prefer
```rust
use std::sync::Mutex;

let total = Mutex::new(0);
let guard = total.lock().expect("another thread panicked while updating the total");
# assert_eq!(*guard, 0);
```
> `.expect("another thread panicked while updating the total")` Stops here, and says why

## CON-02 Don't hold a lock across `.await`
level: must
enforce: clippy::await_holding_lock, clippy::await_holding_refcell_ref
sources: clippy:await_holding_lock, tokio:mutex

A task can be paused at `.await` for a long time. If it's holding a `std::sync::Mutex`, other tasks block their threads waiting for it, and the runtime can deadlock. Take what you need, release the lock, then await.

### Avoid
```rust,no_run
# use std::sync::Mutex;
# async fn send(_: u32) {}
async fn report(count: &Mutex<u32>) {
    let guard = count.lock().unwrap();
    send(*guard).await;
}
```
> `let guard` Still locked while the send below waits

### Prefer
```rust,no_run
# use std::sync::Mutex;
# async fn send(_: u32) {}
async fn report(count: &Mutex<u32>) {
    let current = *count.lock().expect("counter lock poisoned");
    send(current).await;
}
```
> `*count.lock()` Copies the number out, and unlocks at the end of this line

## CON-03 Keep blocking work off the async runtime
level: must
sources: tokio:spawn_blocking, microsoft:M-YIELD-POINTS

An async runtime runs many tasks on a few threads. One long computation or blocking call stalls everything else on that thread. Send blocking I/O to `spawn_blocking`, and have long CPU loops yield. Microsoft suggests a yield point about every 10 to 100 microseconds of CPU work.

### Avoid
```rust,no_run
async fn load() -> std::io::Result<String> {
    std::fs::read_to_string("big.json")
}
```
> `std::fs::read_to_string` Every other task on this thread waits for the disk

### Prefer
```rust,no_run
async fn load() -> std::io::Result<String> {
    tokio::task::spawn_blocking(|| std::fs::read_to_string("big.json"))
        .await
        .expect("the read task does not panic and is never aborted")
}
```
> `spawn_blocking` Moves the wait to a thread that's meant for it

## CON-04 Make public types and futures `Send`
level: should
enforce: clippy::future_not_send
sources: microsoft:M-TYPES-SEND, api:C-SEND-SYNC

Multi-threaded runtimes move tasks between threads, so one `!Send` type makes a whole call chain unusable there. It's easy to lose `Send` by accident, for example by holding an `Rc` across an `.await`. A one-line check at compile time catches it.

### Prefer
```rust
pub struct Client {
    base: String,
}

const fn assert_send<T: Send>() {}
const _: () = assert_send::<Client>();
```
> `assert_send::<Client>()` Add an Rc to Client and the build fails here

## CON-05 Bound every queue
level: should
sources: tokio:channels, nist:PW.5.1

An unbounded channel turns a slow consumer into an out-of-memory crash. A bounded one makes the producer wait or shed load, and you choose which. Pick the size on purpose and write down why.

### Avoid
```rust
use std::sync::mpsc;

let (tx, rx) = mpsc::channel::<Vec<u8>>();
# drop((tx, rx));
```
> `mpsc::channel` Grows until memory runs out if the reader is slow

### Prefer
```rust
use std::sync::mpsc;

/// About one second of traffic at peak. Beyond that we drop, not wait.
const QUEUE: usize = 1_024;

let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(QUEUE);
if tx.try_send(vec![1]).is_err() {
    eprintln!("queue full, packet dropped");
}
# assert_eq!(rx.recv().unwrap(), [1]);
```
> `(QUEUE)` The limit, and above it the reason for it
> `.is_err()` Full is a case you've decided about

## CON-06 Let the application own threads and global state
level: should
sources: google:dont-start-new-threads-through-the-rust-standard-library-chrome, microsoft:M-AVOID-STATICS

A library that starts its own threads or keeps its own globals takes decisions that belong to the program. Globals also surprise you when two versions of a crate end up in one build, because each version gets its own copy. Pass state in, and let the caller choose where the work runs.

### Avoid
```rust
use std::sync::atomic::{AtomicU64, Ordering};

static REQUESTS: AtomicU64 = AtomicU64::new(0);

pub fn record() {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
}
# record();
```
> `static REQUESTS` Two users of this crate in one program share one count

### Prefer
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
# let m = Metrics::default(); m.record();
# assert_eq!(m.requests.load(Ordering::Relaxed), 1);
```
> `&self` The application decides how many there are
