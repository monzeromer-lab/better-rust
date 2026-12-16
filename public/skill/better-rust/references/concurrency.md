# Concurrency and async

The compiler rules out data races. Deadlocks, stalled executors and unbounded queues are still yours to prevent.

## CON-01 Don't carry on with data behind a poisoned lock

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

Exceptions: If the lock has to stay held while you wait, for example around one shared connection, use `tokio::sync::Mutex`. It's slower, so use it only there.

Where sources differ: Oxide advises against Tokio's mutex altogether, because a task cancelled while it holds the lock can leave the data half changed. If you use one, read CON-08.

See also:
- CON-07 Take locks in one fixed order
- CON-08 Know what's lost when a future is dropped

Sources:
- Clippy await_holding_lock: [Holding a lock across an await point](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_lock)
- Tokio: [Which kind of mutex should you use?](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)
- Oxide RFD 400: [Dealing with cancel safety in async Rust](https://rfd.shared.oxide.computer/rfd/400)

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

## CON-04 Make public types and futures `Send`

Level: Should
Can be checked by, but off in the setup file: `clippy::future_not_send`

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

See also:
- UNS-07 Don't implement `Send` or `Sync` by hand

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

See also:
- SEC-04 Put a limit on everything you read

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

Exceptions: A `static` is fine when a second copy of it would do no harm, such as a cache that only saves time.

Where sources differ: The thread rule cited here is for Chromium, which uses its own task system. Applying it to every library is this guide's judgement.

Sources:
- Google: [Don’t start new threads through the Rust standard library](https://google.github.io/styleguide/rustguide.html#dont-start-new-threads-through-the-rust-standard-library-chrome)
- Microsoft M-AVOID-STATICS: [Avoid statics](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-AVOID-STATICS)

## CON-07 Take locks in one fixed order

Level: Should

If one thread holds A and wants B while another holds B and wants A, both wait forever. Nothing panics and nothing is logged. Pick an order, such as the lowest id first, and take every pair of locks that way. Better still, hold one lock at a time, or put the data that changes together behind a single lock.

Avoid:

```rust
use std::sync::Mutex;

struct Account { id: u32, cents: Mutex<u64> }

fn can_merge(a: &Account, b: &Account, limit: u64) -> bool {
    let a = a.cents.lock().expect("balance lock poisoned");
    let b = b.cents.lock().expect("balance lock poisoned");
    a.checked_add(*b).is_some_and(|sum| sum <= limit)
}
```

- `let b`: Stuck forever if another thread calls this with the two swapped

Prefer:

```rust
use std::sync::Mutex;

struct Account { id: u32, cents: Mutex<u64> }

fn can_merge(a: &Account, b: &Account, limit: u64) -> bool {
    assert_ne!(a.id, b.id, "can't merge an account with itself");
    let (low, high) = if a.id < b.id { (a, b) } else { (b, a) };
    let low = low.cents.lock().expect("balance lock poisoned");
    let high = high.cents.lock().expect("balance lock poisoned");
    low.checked_add(*high).is_some_and(|sum| sum <= limit)
}
```

- `assert_ne!(a.id, b.id`: Locking the same account twice would also never return
- `if a.id < b.id`: Every caller locks the lowest id first

See also:
- CON-02 Don't hold a lock across `.await`

Sources:
- CERT CON35-C: [Avoid deadlock by locking in a predefined order](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/concurrency-con/con35-c)

## CON-08 Know what's lost when a future is dropped

Level: Must

Dropping a future stops it at its last `.await`, with the work half done. `select!` drops the branches that lose, and `timeout` drops what it was waiting for. Some calls can be dropped and started again without loss, such as `recv` on a Tokio channel. Others can't: `read_exact` and `write_all` forget how far they got. Look for "Cancel safety" in the documentation, or create the future once and keep polling it.

Avoid:

```rust
use std::{io, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt};

async fn read_frame(mut input: impl AsyncRead + Unpin) -> io::Result<[u8; 4]> {
    let mut frame = [0; 4];
    loop {
        tokio::select! {
            done = input.read_exact(&mut frame) => return done.map(|_| frame),
            () = tokio::time::sleep(Duration::from_secs(1)) => println!("still waiting"),
        }
    }
}
```

- `input.read_exact(&mut frame)`: Starts again on every turn, so bytes already read are lost

Prefer:

```rust
use std::{io, time::Duration};
use tokio::io::{AsyncRead, AsyncReadExt};

async fn read_frame(mut input: impl AsyncRead + Unpin) -> io::Result<[u8; 4]> {
    let mut frame = [0; 4];
    {
        let mut read = std::pin::pin!(input.read_exact(&mut frame));
        loop {
            tokio::select! {
                done = &mut read => break done?,
                () = tokio::time::sleep(Duration::from_secs(1)) => println!("still waiting"),
            };
        }
    };
    Ok(frame)
}
```

- `pin!(input.read_exact(&mut frame))`: Created once, before the loop
- `&mut read`: Carries on with the same read, so nothing is lost

See also:
- CON-02 Don't hold a lock across `.await`
- CON-09 Put a time limit on every wait for the outside world

Sources:
- Tokio: [select!: cancellation safety](https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety)
- Oxide RFD 400: [Dealing with cancel safety in async Rust](https://rfd.shared.oxide.computer/rfd/400)

## CON-09 Put a time limit on every wait for the outside world

Level: Should

A server that accepts your connection and then says nothing can hold a task, its memory and its connection forever. Enough of those and your service stops too. Choose the limit from how long the other side normally takes, and treat running out of time as an ordinary error. Before you retry, check that doing the work twice does no harm.

Avoid:

```rust
use tokio::net::TcpStream;

async fn connect(address: &str) -> io::Result<TcpStream> {
    TcpStream::connect(address).await
}
```

- `.await`: Could wait for minutes, and you didn't choose how long

Prefer:

```rust
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};

/// Nearly every connection is made within 200 ms.
const CONNECT_LIMIT: Duration = Duration::from_secs(2);

async fn connect(address: &str) -> io::Result<TcpStream> {
    timeout(CONNECT_LIMIT, TcpStream::connect(address)).await?
}
```

- `.await?`: Too slow becomes an `io::Error` of the kind `TimedOut`

Note: A timeout drops the future it was waiting for (see CON-08). It also can't interrupt blocking code, because it only gets a turn when the task yields.

See also:
- CON-08 Know what's lost when a future is dropped

Sources:
- Amazon Web Services: [Timeouts, retries, and backoff with jitter](https://builder.aws.com/content/3EumjoZascWd1oZiEgL8ORlv3qE/timeouts-retries-and-backoff-with-jitter)
- Tokio: [timeout](https://docs.rs/tokio/latest/tokio/time/fn.timeout.html)

