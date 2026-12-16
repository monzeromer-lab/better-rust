# API-04 Borrow the most general type you can

Level: Should
Checked by: `clippy::ptr_arg`, `clippy::borrowed_box`

Take `&str` rather than `&String`, `&[T]` rather than `&Vec<T>`, and `Option<&T>` rather than `&Option<T>`. Callers holding something else then don't have to allocate to call you. If you need to own the value, take it by value and let the caller decide whether to clone.

Avoid:

```rust
fn longest(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).max().unwrap_or(0)
}
```

- `&Vec<String>`: A caller with an array has to build a Vec first

Prefer:

```rust
fn longest(words: &[String]) -> usize {
    words.iter().map(String::len).max().unwrap_or(0)
}
```

- `&[String]`: Takes a Vec, an array or part of either

Where sources differ: Microsoft goes a step further and recommends `impl AsRef<str>` over `&str`. This guide follows Google and keeps the plain reference: it reads more easily, and the function is compiled once rather than once per type.

Sources:
- Google: [Accept flexible references for immutable data](https://google.github.io/styleguide/rustguide.html#accept-flexible-references-for-immutable-data)
- Microsoft M-IMPL-ASREF: [Accept `impl AsRef<>` where feasible](https://microsoft.github.io/rust-guidelines/guidelines/libs/interop/index.html#M-IMPL-ASREF)
- Rust project C-CALLER-CONTROL: [Caller decides where to copy and place data](https://rust-lang.github.io/api-guidelines/flexibility.html#caller-decides-where-to-copy-and-place-data-c-caller-control)
