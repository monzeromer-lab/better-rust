# CON-04 Make public types and futures `Send`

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
