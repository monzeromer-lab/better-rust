# UNS-09 Use `unsafe` only to mean undefined behaviour

Level: Should

Deleting a database is dangerous, but it's not undefined behaviour. If `unsafe` also means "be careful", reviewers stop reading it as a memory-safety warning. Use a clear name or a confirmation type for operations that are merely destructive.

Avoid:

```rust
impl Db {
    pub unsafe fn drop_all_tables(&self) {}
}
```

- `unsafe fn`: Dangerous for the business, but no memory is at risk

Prefer:

```rust
/// Proof that the caller confirmed the deletion.
pub struct Confirmed(());

impl Db {
    pub fn drop_all_tables(&self, _confirmed: Confirmed) {}
}
```

- `_confirmed: Confirmed`: The caller can't get here without confirming

Sources:
- Microsoft M-UNSAFE-IMPLIES-UB: [Unsafe implies undefined behavior](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE-IMPLIES-UB)
