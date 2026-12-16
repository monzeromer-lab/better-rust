# UNS-01 Forbid unsafe code unless the crate needs it

Level: Must
Checked by: `unsafe_code = "forbid"`

There are three good reasons to write `unsafe`: calling foreign code or hardware, building an abstraction that doesn't exist yet, and a performance problem you have measured. Shortening code, dodging a lifetime, or forcing a type to be `Send` are not among them. Turn the lint on by default, so that needing `unsafe` becomes a visible decision.

Prefer:

```toml
[lints.rust]
unsafe_code = "forbid"
```

- `"forbid"`: Unlike "deny", no #[allow] further down can undo it

Where sources differ: Chromium needs no extra approval for unsafe code and leaves it to ordinary review. Fuchsia sends every unsafe change to a dedicated reviewer. Google's Android team reports that about 4% of its Rust is inside `unsafe` blocks and says a total ban isn't workable for an operating system.

Sources:
- ANSSI LANG-UNSAFE: [Don't use unsafe blocks](https://anssi-fr.github.io/rust-guide/unsafe/generalities.html#LANG-UNSAFE)
- Google: [Unsafe code](https://google.github.io/styleguide/rustguide.html#unsafe-code)
- Microsoft M-UNSAFE: [Unsafe needs reason, should be avoided](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-UNSAFE)
- Chromium (Google): [Using unsafe code in first-party Chromium code](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/unsafe.md)
- Fuchsia (Google): [Unsafe code in Rust](https://fuchsia.googlesource.com/fuchsia/+/master/docs/development/languages/rust/unsafe.md)
- Android (Google): [Rust in Android: move fast and fix things](https://blog.google/security/rust-in-android-move-fast-fix-things/)
