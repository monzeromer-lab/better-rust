# OWN-02 Don't clone to quiet the borrow checker

Level: Should
Checked by: `clippy::redundant_clone`, `clippy::needless_pass_by_value`

A clone you don't need costs time, and it also creates a second copy that can drift from the first. Borrow for a shorter time, or split the struct. Clone when you need an independent copy, or when the borrowed version would be much harder to read.

Avoid:

```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    let lines = order.lines.clone();
    order.total = lines.iter().sum();
}
```

- `order.lines.clone()`: Copies every line to read it once

Prefer:

```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    order.total = order.lines.iter().sum();
}
```

- `order.lines.iter()`: Two different fields, so the borrow checker is happy

Sources:
- Google: [Prefer borrows over deep copies](https://google.github.io/styleguide/rustguide.html#prefer-borrows-over-deep-copies)
- Rust project C-CALLER-CONTROL: [Caller decides where to copy and place data](https://rust-lang.github.io/api-guidelines/flexibility.html#caller-decides-where-to-copy-and-place-data-c-caller-control)
