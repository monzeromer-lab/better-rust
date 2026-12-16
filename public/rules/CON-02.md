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

Sources:
- Clippy await_holding_lock: [Holding a lock across an await point](https://rust-lang.github.io/rust-clippy/stable/index.html#await_holding_lock)
- Tokio: [Which kind of mutex should you use?](https://docs.rs/tokio/latest/tokio/sync/struct.Mutex.html)
