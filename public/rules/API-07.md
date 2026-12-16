# API-07 Reach for concrete types, then generics, then `dyn`

Level: Should

Don't write a trait for a type that has one implementation. Interfaces "just in case" are a habit from other languages, and here they cost readability and compile-time checks. Add a trait when you have generic code to write, and `dyn` when the set of types is only known at runtime.

Avoid:

```rust
trait Clock {
    fn now_ms(&self) -> u64;
}

struct Report {
    clock: std::rc::Rc<dyn Clock>,
}
```

- `std::rc::Rc<dyn Clock>`: A trait, an allocation and a lost Send, all to pass one number

Prefer:

```rust
struct Report {
    created_ms: u64,
}

impl Report {
    /// The caller reads the clock, so a test can pass any time it likes.
    fn new(created_ms: u64) -> Self {
        Self { created_ms }
    }
}
```

- `created_ms: u64) -> Self`: A test passes a plain number

See also:
- TEST-03 Make time, files and the network replaceable

Sources:
- Microsoft M-DI-HIERARCHY: [Prefer types over generics, generics over dyn traits](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-DI-HIERARCHY)
- Google: [Generics versus dyn Trait](https://google.github.io/styleguide/rustguide.html#generics-versus-dyn-trait)
- Google: [When to define a trait versus an inherent implementation](https://google.github.io/styleguide/rustguide.html#when-to-define-a-trait-versus-an-inherent-implementation)
