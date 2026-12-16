# Names and documentation

Most code is read by someone who didn't write it. More and more often, that reader is a model.

## DOC-01 Follow Rust's naming conventions exactly

Level: Should
Checked by: `nonstandard_style`, `clippy::wrong_self_convention`

Names carry meaning here. `as_` is free, `to_` costs something, and `into_` consumes the value. Getters have no `get_` prefix. Readers rely on this without checking, so a name that breaks the pattern misleads them.

Avoid:

```rust
impl User {
    fn get_name(&self) -> &str { &self.name }
    fn to_name(self) -> String { self.name }
}
```

- `get_name`: Rust getters have no get_
- `to_name(self)`: "to_" promises a conversion that leaves the original alone

Prefer:

```rust
impl User {
    fn name(&self) -> &str { &self.name }
    fn into_name(self) -> String { self.name }
}
```

- `into_name(self)`: "into_" says the value is used up

Sources:
- ANSSI LANG-NAMING: [Respect naming conventions](https://anssi-fr.github.io/rust-guide/naming.html#LANG-NAMING)
- Rust project C-CASE: [Casing conforms to RFC 430](https://rust-lang.github.io/api-guidelines/naming.html#casing-conforms-to-rfc-430-c-case)
- Rust project C-CONV: [Ad-hoc conversions follow as_, to_, into_ conventions](https://rust-lang.github.io/api-guidelines/naming.html#ad-hoc-conversions-follow-as_-to_-into_-conventions-c-conv)
- Rust project C-GETTER: [Getter names follow Rust convention](https://rust-lang.github.io/api-guidelines/naming.html#getter-names-follow-rust-convention-c-getter)
- Google: [Naming methods](https://google.github.io/styleguide/rustguide.html#naming-methods)

## DOC-02 Choose names that say something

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

## DOC-03 Document every public item in the standard layout

Level: Should
Checked by: `clippy::missing_errors_doc`, `clippy::missing_panics_doc`
Can be checked by, but off in the setup file: `missing_docs`

Start with one short sentence, because it's the one shown in lists. Then add `# Examples`, `# Errors`, `# Panics` and `# Safety` where they apply. Editors, docs.rs and language models all look for those headings.

Prefer:

```rust
/// Parses a duration such as `90s` or `5m`, in seconds.
///
/// # Errors
///
/// Returns the input if the unit is missing or the number is invalid.
///
/// # Examples
///
/// ```
/// assert_eq!(seconds("5m"), Ok(300));
/// ```
pub fn seconds(text: &str) -> Result<u64, &str> {
    let (digits, unit) = match text.strip_suffix('m') {
        Some(rest) => (rest, 60),
        None => (text.strip_suffix('s').ok_or(text)?, 1),
    };
    digits.parse::<u64>().ok().and_then(|n| n.checked_mul(unit)).ok_or(text)
}
```

- `# Errors`: When it fails, and what comes back
- `assert_eq!(seconds("5m"), Ok(300));`: cargo test runs this, so it can't go out of date

See also:
- ERR-03 Panic on bugs, not on bad input
- UNS-03 Document the contract of every `unsafe fn`

Sources:
- Microsoft M-CANONICAL-DOCS: [Documentation has canonical sections](https://microsoft.github.io/rust-guidelines/guidelines/docs/index.html#M-CANONICAL-DOCS)
- Microsoft M-FIRST-DOC-SENTENCE: [First sentence is one line; approx. 15 words](https://microsoft.github.io/rust-guidelines/guidelines/docs/index.html#M-FIRST-DOC-SENTENCE)
- Rust project C-FAILURE: [Function docs include error, panic, and safety considerations](https://rust-lang.github.io/api-guidelines/documentation.html#function-docs-include-error-panic-and-safety-considerations-c-failure)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- Google: [When and how to write documentation](https://google.github.io/styleguide/rustguide.html#when-and-how-to-write-documentation)

## DOC-04 Comment the reason, not the code

Level: Should

The code already says what it does. Write down what it can't say: why this number, what breaks if it changes, which outside system depends on it. A comment that repeats the name of a function is noise.

Avoid:

```rust
// Set the timeout to 86400.
let timeout = 86_400;
```

- `Set the timeout to 86400.`: Repeats the line below and adds nothing

Prefer:

```rust
use std::time::Duration;

/// How long we wait for the upstream batch job.
///
/// The job can take 20 hours at month end. Below 24 hours we'd give up on
/// requests that were going to succeed.
const UPSTREAM_TIMEOUT: Duration = Duration::from_hours(24);
```

- `The job can take 20 hours at month end.`: Now a reader knows what breaks if they lower it

See also:
- AI-05 Keep the agent's notes out of the docs

Sources:
- Microsoft M-DOCUMENTED-MAGIC: [Magic values are documented](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-DOCUMENTED-MAGIC)
- Google: [When and how to write documentation](https://google.github.io/styleguide/rustguide.html#when-and-how-to-write-documentation)

## DOC-05 Give each public item one path

Level: Should

If `db::Connection` is also `Connection`, readers have to work out whether they're the same type. Keep modules private and re-export each item once, by name. Don't offer a prelude or a glob re-export, because what they export changes without anyone deciding it.

Avoid:

```rust
pub mod db {
    pub struct Connection;
}
pub use db::*;
```

- `pub mod db`: The type is at db::Connection, and at Connection too

Prefer:

```rust
mod db {
    pub struct Connection;
}
pub use db::Connection;
```

- `pub use db::Connection;`: One path, and you can move the file without breaking it

Sources:
- Microsoft M-SINGLE-ITEM-PATH: [Items are only visible through one path](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-SINGLE-ITEM-PATH)
- Microsoft M-NO-GLOB-REEXPORTS: [Don't glob re-export items](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-NO-GLOB-REEXPORTS)
- Microsoft M-NO-PRELUDE: [Don't define preludes](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-NO-PRELUDE)
- Google: [Don’t use glob imports](https://google.github.io/styleguide/rustguide.html#dont-use-glob-imports)

## DOC-06 Use macros last

Level: Should

Try a function, then a generic function or a trait, then `macro_rules!`, and only then a procedural macro. Macros slow the build down, confuse editors and hide what code really runs.

Where sources differ: Drafts from the Safety-Critical Rust Consortium go further and propose avoiding procedural and declarative macros in safety-critical code.

Sources:
- Microsoft M-MACRO-LAST-RESORT: [Macros are a last resort](https://microsoft.github.io/rust-guidelines/guidelines/macros/index.html#M-MACRO-LAST-RESORT)
- Google: [Macros](https://google.github.io/styleguide/rustguide.html#macros)
- Microsoft M-EXAMPLE-OVER-PROC: [Prefer 'macros by example' over proc macros](https://microsoft.github.io/rust-guidelines/guidelines/macros/index.html#M-EXAMPLE-OVER-PROC)
- Safety-Critical Rust Consortium gui_h0uG1C9ZjryA: [Shall not use Declarative Macros](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/macros/index.html)
- Safety-Critical Rust Consortium gui_66FSqzD55VRZ: [Procedural macros should not be used](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/macros/index.html)

