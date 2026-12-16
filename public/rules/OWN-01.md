# OWN-01 Prefer one owner to `Rc` and `Arc`

Level: Should

Shared ownership is often a sign that the design hasn't decided who owns what. Try passing a reference, moving the value, or storing an index into a collection first.

Avoid:

```rust
use std::rc::Rc;

fn print_title(title: Rc<String>) {
    println!("{title}");
}
```

- `Rc<String>`: Every caller now needs an Rc, only to print

Prefer:

```rust
fn print_title(title: &str) {
    println!("{title}");
}
```

- `&str`: Borrows, which is all that printing needs

Exceptions: Use `Arc` when threads really do share something, or when every other design would be harder to follow. Keep it out of public signatures.

Where sources differ: Microsoft recommends that long-lived service types, such as a database client, be cheap to `Clone` through an internal `Arc`. The `Arc` stays hidden inside the type, so the two rules agree.

See also:
- OWN-05 Break reference cycles with `Weak`

Sources:
- Google: [Avoid Rc and Arc](https://google.github.io/styleguide/rustguide.html#avoid-rc-and-arc)
- Microsoft M-AVOID-WRAPPERS: [Avoid smart pointers and wrappers in APIs](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-AVOID-WRAPPERS)
- Microsoft M-SERVICES-CLONE: [Services are Clone](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-SERVICES-CLONE)
