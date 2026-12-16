# Names and documentation
slug: docs
lead: Most code is read by someone who didn't write it. More and more often, that reader is a model.
group: healthy

## DOC-01 Follow Rust's naming conventions exactly
level: should
enforce: nonstandard_style, clippy::wrong_self_convention
sources: anssi:LANG-NAMING, api:C-CASE, api:C-CONV, api:C-GETTER, google:naming-methods

Names carry meaning here. `as_` is free, `to_` costs something, and `into_` consumes the value. Getters have no `get_` prefix. Readers rely on this without checking, so a name that breaks the pattern misleads them.

### Avoid
```rust
# struct User { name: String }
impl User {
    fn get_name(&self) -> &str { &self.name }
    fn to_name(self) -> String { self.name }
}
```
> `get_name` Rust getters have no get_
> `to_name(self)` "to_" promises a conversion that leaves the original alone

### Prefer
```rust
# struct User { name: String }
impl User {
    fn name(&self) -> &str { &self.name }
    fn into_name(self) -> String { self.name }
}
# assert_eq!(User { name: "a".into() }.into_name(), "a");
```
> `into_name(self)` "into_" says the value is used up

## DOC-02 Choose names that say something
level: should
optional: clippy::module_name_repetitions
sources: microsoft:M-WEASEL-WORDS, microsoft:M-SHORT-NAMES, google:avoid-abbreviations

`Manager`, `Service` and `Factory` add length without meaning. Name the thing for what it is, such as `Bookings`. Let the module path do its share: `booking::Id`, not `booking::BookingId`. Abbreviate only what any Rust developer would recognise, such as `Fn` or `Addr`.

### Avoid
```rust
pub mod booking {
    pub struct BookingManager;
    pub struct BookingId(u64);
}
```
> `BookingManager` Manages them how? The name doesn't say
> `BookingId(u64)` Callers read booking::BookingId

### Prefer
```rust
pub mod booking {
    pub struct Calendar;
    pub struct Id(u64);
}
```
> `Calendar` Says what it is
> `Id(u64)` Callers read booking::Id

### Differs
Microsoft prefers abbreviations, such as `CallbackFn` over `CallbackFunction`. Google says not to abbreviate unless the short form is widely known. This guide follows Google.

## DOC-03 Document every public item in the standard layout
level: should
enforce: clippy::missing_errors_doc, clippy::missing_panics_doc
optional: missing_docs
sources: microsoft:M-CANONICAL-DOCS, microsoft:M-FIRST-DOC-SENTENCE, api:C-FAILURE, linux:coding-guidelines, google:when-and-how-to-write-documentation
related: UNS-03, ERR-03

Start with one short sentence, because it's the one shown in lists. Then add `# Examples`, `# Errors`, `# Panics` and `# Safety` where they apply. Editors, docs.rs and language models all look for those headings.

### Prefer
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
# assert_eq!(seconds("5m"), Ok(300));
# assert_eq!(seconds("90s"), Ok(90));
# assert_eq!(seconds("5"), Err("5"));
```
> `# Errors` When it fails, and what comes back
> `assert_eq!(seconds("5m"), Ok(300));` cargo test runs this, so it can't go out of date

## DOC-04 Comment the reason, not the code
level: should
sources: microsoft:M-DOCUMENTED-MAGIC, google:when-and-how-to-write-documentation
related: AI-05

The code already says what it does. Write down what it can't say: why this number, what breaks if it changes, which outside system depends on it. A comment that repeats the name of a function is noise.

### Avoid
```rust
// Set the timeout to 86400.
let timeout = 86_400;
```
> `Set the timeout to 86400.` Repeats the line below and adds nothing

### Prefer
```rust
use std::time::Duration;

/// How long we wait for the upstream batch job.
///
/// The job can take 20 hours at month end. Below 24 hours we'd give up on
/// requests that were going to succeed.
const UPSTREAM_TIMEOUT: Duration = Duration::from_hours(24);
```
> `The job can take 20 hours at month end.` Now a reader knows what breaks if they lower it

## DOC-05 Give each public item one path
level: should
sources: microsoft:M-SINGLE-ITEM-PATH, microsoft:M-NO-GLOB-REEXPORTS, microsoft:M-NO-PRELUDE, google:dont-use-glob-imports

If `db::Connection` is also `Connection`, readers have to work out whether they're the same type. Keep modules private and re-export each item once, by name. Don't offer a prelude or a glob re-export, because what they export changes without anyone deciding it.

### Avoid
```rust
pub mod db {
    pub struct Connection;
}
pub use db::*;
```
> `pub mod db` The type is at db::Connection, and at Connection too

### Prefer
```rust
mod db {
    pub struct Connection;
}
pub use db::Connection;
```
> `pub use db::Connection;` One path, and you can move the file without breaking it

## DOC-06 Use macros last
level: should
sources: microsoft:M-MACRO-LAST-RESORT, google:macros, microsoft:M-EXAMPLE-OVER-PROC, scrc:gui_h0uG1C9ZjryA, scrc:gui_66FSqzD55VRZ

Try a function, then a generic function or a trait, then `macro_rules!`, and only then a procedural macro. Macros slow the build down, confuse editors and hide what code really runs.

### Differs
Drafts from the Safety-Critical Rust Consortium go further and propose avoiding procedural and declarative macros in safety-critical code.
