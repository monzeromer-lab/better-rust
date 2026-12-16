# Types and API design
slug: api
lead: A good signature makes wrong calls fail to compile and right calls obvious.
group: design

## API-01 Give distinct things distinct types
level: should
sources: api:C-NEWTYPE, google:newtypes-versus-type-aliases, scrc:gui_xztNdXA2oFNC
related: API-02

Two `u64` ids are interchangeable to the compiler, so it can't catch a swapped argument. A newtype costs nothing at runtime. A type alias gives you no protection, because it's the same type under another name.

### Avoid
```rust
fn transfer(from: u64, to: u64, cents: u64) {}
# let (alice, bob) = (1, 2);
transfer(500, alice, bob); // Compiles.
```
> `transfer(500, alice, bob);` The amount went in as the account, and nothing objects

### Prefer
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(u64);

fn transfer(from: AccountId, to: AccountId, amount: Cents) {}
# transfer(AccountId(1), AccountId(2), Cents(500));
```
> `from: AccountId, to: AccountId, amount: Cents` The same mistake no longer compiles

## API-02 Check once, in the constructor
level: should
sources: microsoft:M-STRONG-TYPES-GUARD, api:C-VALIDATE, api:C-STRUCT-PRIVATE, serde:try_from, nist:PW.5.1

When a type has a rule, enforce it where the value is made and keep the field private. Everything after that point can trust the type and needn't check again. Offer `TryFrom` or `FromStr`, never an infallible `From` that could build an invalid value. Deserialising is a constructor too: a plain `#[derive(Deserialize)]` fills in the private field and skips your check.

### Prefer
```rust
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "u8")]
pub struct Month(u8);

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidMonth(pub u8);

impl std::fmt::Display for InvalidMonth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is not a month from 1 to 12", self.0)
    }
}

impl TryFrom<u8> for Month {
    type Error = InvalidMonth;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1..=12 => Ok(Self(value)),
            other => Err(InvalidMonth(other)),
        }
    }
}
# assert!(Month::try_from(12).is_ok());
# assert_eq!(Month::try_from(13), Err(InvalidMonth(13)));
# assert_eq!(serde_json::from_str::<Month>("12").unwrap(), Month(12));
# assert!(serde_json::from_str::<Month>("13").is_err());
```
> `#[serde(try_from = "u8")]` Sends JSON through the same check
> `pub struct Month(u8);` The field is private, so try_from is the only way in
> `1..=12 =>` Checked here and nowhere else

## API-03 Use an enum where a `bool` would be unclear
level: should
enforce: clippy::fn_params_excessive_bools, clippy::struct_excessive_bools
sources: google:prefer-enum-over-bool-in-apis, api:C-CUSTOM-TYPE

`open(path, true, false)` can't be read without looking it up. An enum names the choice where the call is made and leaves room for a third option. Clippy's lints only speak up above three `bool`s, so look out for the first one yourself.

### Avoid
```rust
fn render(text: &str, escape: bool) -> String {
#   if escape { text.replace('<', "&lt;") } else { text.into() }
# }
# let _ =
render("<b>", false);
```
> `false` False what? The reader has to open the function

### Prefer
```rust
#[derive(Debug, Clone, Copy)]
enum Markup {
    Escape,
    Trust,
}

fn render(text: &str, markup: Markup) -> String {
    match markup {
        Markup::Escape => text.replace('<', "&lt;"),
        Markup::Trust => text.to_owned(),
    }
}
# assert_eq!(render("<b>", Markup::Escape), "&lt;b>");
```
> `markup: Markup` A call now reads render(text, Markup::Escape)

## API-04 Borrow the most general type you can
level: should
enforce: clippy::ptr_arg, clippy::borrowed_box
sources: google:accept-flexible-references-for-immutable-data, microsoft:M-IMPL-ASREF, api:C-CALLER-CONTROL

Take `&str` rather than `&String`, `&[T]` rather than `&Vec<T>`, and `Option<&T>` rather than `&Option<T>`. Callers holding something else then don't have to allocate to call you. If you need to own the value, take it by value and let the caller decide whether to clone.

### Avoid
```rust
fn longest(words: &Vec<String>) -> usize {
    words.iter().map(|w| w.len()).max().unwrap_or(0)
}
# assert_eq!(longest(&vec!["ab".into()]), 2);
```
> `&Vec<String>` A caller with an array has to build a Vec first

### Prefer
```rust
fn longest(words: &[String]) -> usize {
    words.iter().map(String::len).max().unwrap_or(0)
}
# assert_eq!(longest(&["ab".into()]), 2);
```
> `&[String]` Takes a Vec, an array or part of either

### Differs
Microsoft goes a step further and recommends `impl AsRef<str>` over `&str`. This guide follows Google and keeps the plain reference: it reads more easily, and the function is compiled once rather than once per type.

## API-05 Implement the common traits
level: should
enforce: missing_debug_implementations
sources: api:C-COMMON-TRAITS, microsoft:M-PUBLIC-DEBUG, google:use-derive-if-possible

Users of your crate can't add `Debug`, `Clone`, `PartialEq` or `Hash` to your type, because of the orphan rule. Derive the ones that make sense before you publish. Every public type should have `Debug`, written by hand if the type holds a secret (see SEC-01).

### Prefer
```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}
```
> `Debug, Clone, PartialEq, Eq, Hash` Other crates can't add these for you later

### Differs
Google's guide separates library code, which should anticipate these needs, from application code, which adds traits when something needs them.

## API-06 Use a builder once optional settings pile up
level: consider
enforce: clippy::too_many_arguments
sources: microsoft:M-INIT-BUILDER, microsoft:M-BUILD-RESULT, api:C-BUILDER

For one or two options, constructors such as `new` and `with_timeout` are simpler. Beyond that, a builder reads better and can grow without breaking callers. Keep the setters infallible and validate everything in `build()`, where rules that span several fields can be checked.

### Prefer
```rust
#[derive(Debug)]
pub struct Pool {
    min: u32,
    max: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct MinAboveMax {
    pub min: u32,
    pub max: u32,
}
# impl std::fmt::Display for MinAboveMax {
#     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
#         write!(f, "min {} is greater than max {}", self.min, self.max)
#     }
# }
# impl std::error::Error for MinAboveMax {}

#[derive(Debug, Default)]
pub struct PoolBuilder {
    min: u32,
    max: Option<u32>,
}

impl Pool {
    pub fn builder() -> PoolBuilder {
        PoolBuilder::default()
    }
}

impl PoolBuilder {
    pub fn min(mut self, min: u32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: u32) -> Self {
        self.max = Some(max);
        self
    }

    pub fn build(self) -> Result<Pool, MinAboveMax> {
        let max = self.max.unwrap_or(10);
        if self.min > max {
            return Err(MinAboveMax { min: self.min, max });
        }
        Ok(Pool { min: self.min, max })
    }
}
# assert!(Pool::builder().min(20).build().is_err());
# assert!(Pool::builder().min(2).max(4).build().is_ok());
```
> `mut self, min: u32` Takes and returns self, so calls chain
> `if self.min > max` Settings are checked together, once, at the end
> `Result<Pool, MinAboveMax>` An error of its own, which also needs Display and Error (ERR-05)

## API-07 Reach for concrete types, then generics, then `dyn`
level: should
sources: microsoft:M-DI-HIERARCHY, google:generics-versus-dyn-trait, google:when-to-define-a-trait-versus-an-inherent-implementation

Don't write a trait for a type that has one implementation. Interfaces "just in case" are a habit from other languages, and here they cost readability and compile-time checks. Add a trait when you have generic code to write, and `dyn` when the set of types is only known at runtime.

### Avoid
```rust
trait Clock {
    fn now_ms(&self) -> u64;
}

struct Report {
    clock: std::rc::Rc<dyn Clock>,
}
```
> `std::rc::Rc<dyn Clock>` A trait, an allocation and a lost Send, all to pass one number

### Prefer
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
# assert_eq!(Report::new(5).created_ms, 5);
```
> `created_ms: u64) -> Self` A test passes a plain number

## API-08 Leave room for public types to grow
level: consider
optional: clippy::exhaustive_enums
sources: google:apply-non_exhaustive-to-publicly-exposed-enums, api:C-STRUCT-PRIVATE, microsoft:M-DONT-LEAK-TYPES
related: API-09, API-10

Adding a variant to a public enum, or a field to a public struct, breaks every caller that matched or built it. Use `#[non_exhaustive]` or private fields where you expect growth. Keep third-party types out of your public API for the same reason: their breaking release becomes yours.

### Prefer
```rust
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Gzip,
}
```
> `#[non_exhaustive]` Other crates need a wildcard arm, so a new variant won't break them

### Except
Skip it for sets that really are closed, such as the days of the week. There, an exhaustive `match` is a benefit to the caller.

## API-09 Match every variant of your own enums
level: should
enforce: clippy::wildcard_enum_match_arm
sources: google:dont-omit-patterns-on-non_exhaustive-enums-when-matching, google:prefer-pattern-matching-over-check-then-unwrap

A `_` arm hides the next variant someone adds. List them all and the compiler will point to every place that needs a decision. When you care about only one variant, `if let` or `let … else` says so.

### Avoid
```rust
# #[derive(Clone, Copy)]
enum Role { Admin, Editor, Guest }

fn can_write(role: Role) -> bool {
    match role {
        Role::Guest => false,
        _ => true,
    }
}
# assert!(can_write(Role::Admin) && can_write(Role::Editor));
```
> `_ => true,` Add a Viewer role and it can write

### Prefer
```rust
# #[derive(Clone, Copy)]
enum Role { Admin, Editor, Guest }

fn can_write(role: Role) -> bool {
    match role {
        Role::Admin | Role::Editor => true,
        Role::Guest => false,
    }
}
# assert!(can_write(Role::Admin) && !can_write(Role::Guest) && can_write(Role::Editor));
```
> `Role::Admin | Role::Editor => true,` Add a role and this stops compiling until you decide

## API-10 Check for breaking changes before you publish
level: should
enforce: cargo semver-checks
sources: cargo:semver
related: DEP-05

Cargo gives your users every release it considers compatible, often without them asking. If one of those breaks their build, they find out before you do. Some breaks are easy to miss: a new private field can take `Send` away from a public type, and a new variant breaks every exhaustive `match`. Run the check before each release. If it finds a break you mean to keep, raise the major version, or the middle number while you're still at 0.x.

### Avoid
```rust
use std::rc::Rc;

// Released as 1.4.1. Version 1.4.0 had no `cache`.
pub struct Client {
    base: String,
    cache: Rc<str>,
}
```
> `cache: Rc<str>` Private, yet Client is no longer Send, so callers that spawn stop compiling

### Prefer
```bash
cargo semver-checks
cargo publish --dry-run
```
> `semver-checks` Compares your public API with the last release
> `--dry-run` Packs and builds the crate, and uploads nothing

### Note
A clean result isn't proof. The tool can't compare types yet, so it misses a parameter that changes from `String` to `i64`. Read the changes to your public API as well.

## API-11 Don't use `Deref` to imitate inheritance
level: should
sources: api:C-DEREF
related: AI-04

`Deref` is for smart pointers such as `Box` and `Arc`. The compiler applies it without being asked, so a type that derefs to its "parent" is accepted wherever the parent is. It isn't inheritance either: the parent's methods never see your type. Hold the other type in a field, and write out the few methods you want to pass on.

### Avoid
```rust
use std::ops::Deref;

struct User { id: u32 }
struct Admin { user: User }

impl Deref for Admin {
    type Target = User;
    fn deref(&self) -> &User { &self.user }
}

fn delete(user: &User) -> u32 { user.id }

# let admin = Admin { user: User { id: 1 } };
delete(&admin); // Compiles.
```
> `type Target = User;` An admin now counts as a user everywhere, and nothing says so
> `delete(&admin);` Was deleting an admin meant to be allowed?

### Prefer
```rust
struct User { id: u32 }
struct Admin { user: User }

impl Admin {
    fn as_user(&self) -> &User { &self.user }
}

fn delete(user: &User) -> u32 { user.id }

# let admin = Admin { user: User { id: 1 } };
delete(admin.as_user());
```
> `as_user(&self)` Someone has to ask for it by name
> `delete(admin.as_user());` A reviewer can see what's being deleted

### Except
Implement `Deref` when your type really is a pointer to one value it owns or borrows, as `Box`, `Arc` and `String` are.
