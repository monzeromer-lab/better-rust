# NUM-04 Use `get` or iterators instead of unchecked indexing

Level: Should
Can be checked by, but off in the setup file: `clippy::indexing_slicing`, `clippy::string_slice`

`v[i]` panics when `i` is out of range, and slicing a `str` panics inside a multi-byte character. If the index comes from input, use `get` and handle `None`. If you're walking the whole collection, iterate.

Avoid:

```rust
fn field(row: &[&str], column: usize) -> String {
    row[column].to_owned()
}
```

- `row[column]`: Panics on a short row

Prefer:

```rust
fn field<'a>(row: &[&'a str], column: usize) -> Option<&'a str> {
    row.get(column).copied()
}
```

- `row.get(column)`: A short row gives None

Exceptions: Plain indexing is fine when the bound has just been checked, in the same function.

Sources:
- ANSSI LANG-ARRINDEXING: [Test properly array indexing or use the get method](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ARRINDEXING)
