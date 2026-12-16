# CON-07 Take locks in one fixed order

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
