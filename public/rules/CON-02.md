# CON-02 Don't hold a lock across `.await`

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
