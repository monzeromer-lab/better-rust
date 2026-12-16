# CON-05 Bound every queue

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
