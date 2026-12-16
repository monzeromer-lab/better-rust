# Concurrency and async
slug: concurrency
lead: The compiler rules out data races. Deadlocks, stalled executors and unbounded queues are still yours to prevent.
group: design

## CON-01 Don't carry on with data behind a poisoned lock
level: should
sources: google:handling-poison, microsoft:M-PANIC-IS-STOP, std:mutex-poisoning
related: ERR-03

A poisoned `Mutex` means a thread panicked while holding it, so the data may be half-written. Don't recover it with `into_inner()`. Calling `expect` on the lock is the right response: one thread has already hit a bug, and this spreads the stop.

### Avoid
```rust
use std::sync::Mutex;

struct Stats { count: u64, total: u64 }

fn mean(stats: &Mutex<Stats>) -> Option<u64> {
    let stats = stats.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    stats.total.checked_div(stats.count)
}
# assert_eq!(mean(&Mutex::new(Stats { count: 2, total: 9 })), Some(4));
```
> `poisoned.into_inner()` The count may be one ahead of the total, so the mean is wrong

### Prefer
```rust
use std::sync::Mutex;

struct Stats { count: u64, total: u64 }

fn mean(stats: &Mutex<Stats>) -> Option<u64> {
    let stats = stats.lock().expect("a thread panicked while updating the stats");
    stats.total.checked_div(stats.count)
}
# assert_eq!(mean(&Mutex::new(Stats { count: 2, total: 9 })), Some(4));
```
> `.expect("a thread panicked while updating the stats")` Stops here, and says why

### Except
You may recover if you first replace the data, or check that it's consistent. Then call `clear_poison`.

### Differs
Google says never to reach inside a poisoned lock. The standard library documents recovery for data you have replaced or checked, and that's the exception allowed here.

## CON-02 Don't hold a lock across `.await`
level: must
enforce: clippy::await_holding_lock, clippy::await_holding_refcell_ref
sources: clippy:await_holding_lock, tokio:mutex, oxide:rfd-400
related: CON-07, CON-08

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

### Except
If the lock has to stay held while you wait, for example around one shared connection, use `tokio::sync::Mutex`. It's slower, so use it only there.

### Differs
Oxide advises against Tokio's mutex altogether, because a task cancelled while it holds the lock can leave the data half changed. If you use one, read CON-08.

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
use std::{fs, io};

async fn load() -> io::Result<String> {
    tokio::task::spawn_blocking(|| fs::read_to_string("big.json"))
        .await
        .map_err(io::Error::other)?
}
```
> `spawn_blocking` Moves the wait to a thread that's meant for it
> `.map_err(io::Error::other)?` The task can panic, or be cancelled when the runtime shuts down

### Note
For a whole file, `tokio::fs::read_to_string` does this for you.

## CON-04 Make public types and futures `Send`
level: should
optional: clippy::future_not_send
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
related: SEC-04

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

### Except
A `static` is fine when a second copy of it would do no harm, such as a cache that only saves time.

### Differs
The thread rule cited here is for Chromium, which uses its own task system. Applying it to every library is this guide's judgement.

## CON-07 Take locks in one fixed order
level: should
sources: cert:CON35-C

If one thread holds A and wants B while another holds B and wants A, both wait forever. Nothing panics and nothing is logged. Pick an order, such as the lowest id first, and take every pair of locks that way. Better still, hold one lock at a time, or put the data that changes together behind a single lock.

### Avoid
```rust
use std::sync::Mutex;

struct Account { id: u32, cents: Mutex<u64> }

fn can_merge(a: &Account, b: &Account, limit: u64) -> bool {
    let a = a.cents.lock().expect("balance lock poisoned");
    let b = b.cents.lock().expect("balance lock poisoned");
    a.checked_add(*b).is_some_and(|sum| sum <= limit)
}
# let (x, y) = (Account { id: 1, cents: Mutex::new(5) }, Account { id: 2, cents: Mutex::new(1) });
# assert!(can_merge(&x, &y, 6));
```
> `let b` Stuck forever if another thread calls this with the two swapped

### Prefer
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
# let x = Account { id: 1, cents: Mutex::new(5) };
# let y = Account { id: 2, cents: Mutex::new(1) };
# std::thread::scope(|s| {
#     s.spawn(|| for _ in 0..10_000 { assert!(can_merge(&x, &y, 6)); });
#     s.spawn(|| for _ in 0..10_000 { assert!(can_merge(&y, &x, 6)); });
# });
```
> `assert_ne!(a.id, b.id` Locking the same account twice would also never return
> `if a.id < b.id` Every caller locks the lowest id first

## CON-08 Know what's lost when a future is dropped
level: must
sources: tokio:select, oxide:rfd-400
related: CON-09

Dropping a future stops it at its last `.await`, with the work half done. `select!` drops the branches that lose, and `timeout` drops what it was waiting for. Some calls can be dropped and started again without loss, such as `recv` on a Tokio channel. Others can't: `read_exact` and `write_all` forget how far they got. Look for "Cancel safety" in the documentation, or create the future once and keep polling it.

### Avoid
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
> `input.read_exact(&mut frame)` Starts again on every turn, so bytes already read are lost

### Prefer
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
# use tokio::io::AsyncWriteExt;
# tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(async {
#     let (mut tx, rx) = tokio::io::duplex(8);
#     let send = async {
#         tx.write_all(&[1, 2]).await.unwrap();
#         tokio::time::sleep(Duration::from_millis(1200)).await;
#         tx.write_all(&[3, 4]).await.unwrap();
#     };
#     let (frame, ()) = tokio::join!(read_frame(rx), send);
#     assert_eq!(frame.unwrap(), [1, 2, 3, 4]);
# });
```
> `pin!(input.read_exact(&mut frame))` Created once, before the loop
> `&mut read` Carries on with the same read, so nothing is lost

## CON-09 Put a time limit on every wait for the outside world
level: should
sources: aws:timeouts, tokio:timeout

A server that accepts your connection and then says nothing can hold a task, its memory and its connection forever. Enough of those and your service stops too. Choose the limit from how long the other side normally takes, and treat running out of time as an ordinary error. Before you retry, check that doing the work twice does no harm.

### Avoid
```rust,no_run
# use std::io;
use tokio::net::TcpStream;

async fn connect(address: &str) -> io::Result<TcpStream> {
    TcpStream::connect(address).await
}
```
> `.await` Could wait for minutes, and you didn't choose how long

### Prefer
```rust,no_run
# use std::io;
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};

/// Nearly every connection is made within 200 ms.
const CONNECT_LIMIT: Duration = Duration::from_secs(2);

async fn connect(address: &str) -> io::Result<TcpStream> {
    timeout(CONNECT_LIMIT, TcpStream::connect(address)).await?
}
```
> `.await?` Too slow becomes an `io::Error` of the kind `TimedOut`

### Note
A timeout drops the future it was waiting for (see CON-08). It also can't interrupt blocking code, because it only gets a turn when the task yields.
