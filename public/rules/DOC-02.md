# DOC-02 Choose names that say something

Level: Should
Can be checked by, but off in the setup file: `clippy::module_name_repetitions`

`Manager`, `Service` and `Factory` add length without meaning. Name the thing for what it is, such as `Bookings`. Let the module path do its share: `booking::Id`, not `booking::BookingId`. Abbreviate only what any Rust developer would recognise, such as `Fn` or `Addr`.

Avoid:

```rust
pub mod booking {
    pub struct BookingManager;
    pub struct BookingId(u64);
}
```

- `BookingManager`: Manages them how? The name doesn't say
- `BookingId(u64)`: Callers read booking::BookingId

Prefer:

```rust
pub mod booking {
    pub struct Calendar;
    pub struct Id(u64);
}
```

- `Calendar`: Says what it is
- `Id(u64)`: Callers read booking::Id

Where sources differ: Microsoft prefers abbreviations, such as `CallbackFn` over `CallbackFunction`. Google says not to abbreviate unless the short form is widely known. This guide follows Google.

Sources:
- Microsoft M-WEASEL-WORDS: [Names are free of weasel words](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-WEASEL-WORDS)
- Microsoft M-SHORT-NAMES: [Names of items are short](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-SHORT-NAMES)
- Google: [Avoid abbreviations](https://google.github.io/styleguide/rustguide.html#avoid-abbreviations)
