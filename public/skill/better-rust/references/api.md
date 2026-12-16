# Types and API design

A good signature makes wrong calls fail to compile and right calls obvious.

## API-01 Give distinct things distinct types

Level: Should

Two `u64` ids are interchangeable to the compiler, so it can't catch a swapped argument. A newtype costs nothing at runtime. A type alias gives you no protection, because it's the same type under another name.

Avoid:

```rust
fn transfer(from: u64, to: u64, cents: u64) {}
transfer(500, alice, bob); // Compiles.
```

- `transfer(500, alice, bob);`: The amount went in as the account, and nothing objects

Prefer:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(u64);

fn transfer(from: AccountId, to: AccountId, amount: Cents) {}
```

- `from: AccountId, to: AccountId, amount: Cents`: The same mistake no longer compiles

See also:
- API-02 Check once, in the constructor

Sources:
- Rust project C-NEWTYPE: [Newtypes provide static distinctions](https://rust-lang.github.io/api-guidelines/type-safety.html#newtypes-provide-static-distinctions-c-newtype)
- Google: [Newtypes versus type aliases](https://google.github.io/styleguide/rustguide.html#newtypes-versus-type-aliases)
- Safety-Critical Rust Consortium gui_xztNdXA2oFNC: [Use strong types to differentiate between logically distinct values](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/types-and-traits/gui_xztNdXA2oFNC.html)

## API-02 Check once, in the constructor

Level: Should

When a type has a rule, enforce it where the value is made and keep the field private. Everything after that point can trust the type and needn't check again. Offer `TryFrom` or `FromStr`, never an infallible `From` that could build an invalid value. Deserialising is a constructor too: a plain `#[derive(Deserialize)]` fills in the private field and skips your check.

Prefer:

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
```

- `#[serde(try_from = "u8")]`: Sends JSON through the same check
- `pub struct Month(u8);`: The field is private, so try_from is the only way in
- `1..=12 =>`: Checked here and nowhere else

See also:
- UNS-04 Wrap unsafe code in a safe API that can't be misused
- API-01 Give distinct things distinct types

Sources:
- Microsoft M-STRONG-TYPES-GUARD: [Newtypes guard their invariants](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-STRONG-TYPES-GUARD)
- Rust project C-VALIDATE: [Functions validate their arguments](https://rust-lang.github.io/api-guidelines/dependability.html#functions-validate-their-arguments-c-validate)
- Rust project C-STRUCT-PRIVATE: [Structs have private fields](https://rust-lang.github.io/api-guidelines/future-proofing.html#structs-have-private-fields-c-struct-private)
- Serde try_from: [Container attributes](https://serde.rs/container-attrs.html#try_from)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)

## API-03 Use an enum where a `bool` would be unclear

Level: Should
Checked by: `clippy::fn_params_excessive_bools`, `clippy::struct_excessive_bools`

`open(path, true, false)` can't be read without looking it up. An enum names the choice where the call is made and leaves room for a third option. Clippy's lints only speak up above three `bool`s, so look out for the first one yourself.

Avoid:

```rust
fn render(text: &str, escape: bool) -> String {
render("<b>", false);
```

- `false`: False what? The reader has to open the function

Prefer:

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
```

- `markup: Markup`: A call now reads render(text, Markup::Escape)

Sources:
- Google: [Prefer enum over bool in APIs](https://google.github.io/styleguide/rustguide.html#prefer-enum-over-bool-in-apis)
- Rust project C-CUSTOM-TYPE: [Arguments convey meaning through types, not bool or Option](https://rust-lang.github.io/api-guidelines/type-safety.html#arguments-convey-meaning-through-types-not-bool-or-option-c-custom-type)

## API-04 Borrow the most general type you can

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

## API-05 Implement the common traits

Level: Should
Checked by: `missing_debug_implementations`

Users of your crate can't add `Debug`, `Clone`, `PartialEq` or `Hash` to your type, because of the orphan rule. Derive the ones that make sense before you publish. Every public type should have `Debug`, written by hand if the type holds a secret (see SEC-01).

Prefer:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}
```

- `Debug, Clone, PartialEq, Eq, Hash`: Other crates can't add these for you later

Where sources differ: Google's guide separates library code, which should anticipate these needs, from application code, which adds traits when something needs them.

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs

Sources:
- Rust project C-COMMON-TRAITS: [Types eagerly implement common traits](https://rust-lang.github.io/api-guidelines/interoperability.html#types-eagerly-implement-common-traits-c-common-traits)
- Microsoft M-PUBLIC-DEBUG: [Public types are Debug](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-PUBLIC-DEBUG)
- Google: [Use #[derive()] if possible](https://google.github.io/styleguide/rustguide.html#use-derive-if-possible)

## API-06 Use a builder once optional settings pile up

Level: Consider
Checked by: `clippy::too_many_arguments`

For one or two options, constructors such as `new` and `with_timeout` are simpler. Beyond that, a builder reads better and can grow without breaking callers. Keep the setters infallible and validate everything in `build()`, where rules that span several fields can be checked.

Prefer:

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
```

- `mut self, min: u32`: Takes and returns self, so calls chain
- `if self.min > max`: Settings are checked together, once, at the end
- `Result<Pool, MinAboveMax>`: An error of its own, which also needs Display and Error (ERR-05)

Sources:
- Microsoft M-INIT-BUILDER: [Complex type construction has builders](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-INIT-BUILDER)
- Microsoft M-BUILD-RESULT: [Builders validate in final `.build()`](https://microsoft.github.io/rust-guidelines/guidelines/libs/resilience/index.html#M-BUILD-RESULT)
- Rust project C-BUILDER: [Builders enable construction of complex values](https://rust-lang.github.io/api-guidelines/type-safety.html#builders-enable-construction-of-complex-values-c-builder)

## API-07 Reach for concrete types, then generics, then `dyn`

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

## API-08 Leave room for public types to grow

Level: Consider
Can be checked by, but off in the setup file: `clippy::exhaustive_enums`

Adding a variant to a public enum, or a field to a public struct, breaks every caller that matched or built it. Use `#[non_exhaustive]` or private fields where you expect growth. Keep third-party types out of your public API for the same reason: their breaking release becomes yours.

Prefer:

```rust
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    None,
    Gzip,
}
```

- `#[non_exhaustive]`: Other crates need a wildcard arm, so a new variant won't break them

Exceptions: Skip it for sets that really are closed, such as the days of the week. There, an exhaustive `match` is a benefit to the caller.

See also:
- API-09 Match every variant of your own enums
- API-10 Check for breaking changes before you publish

Sources:
- Google: [Apply #[non_exhaustive] to publicly-exposed enums](https://google.github.io/styleguide/rustguide.html#apply-non_exhaustive-to-publicly-exposed-enums)
- Rust project C-STRUCT-PRIVATE: [Structs have private fields](https://rust-lang.github.io/api-guidelines/future-proofing.html#structs-have-private-fields-c-struct-private)
- Microsoft M-DONT-LEAK-TYPES: [Don't leak external types](https://microsoft.github.io/rust-guidelines/guidelines/libs/interop/index.html#M-DONT-LEAK-TYPES)

## API-09 Match every variant of your own enums

Level: Should
Checked by: `clippy::wildcard_enum_match_arm`

A `_` arm hides the next variant someone adds. List them all and the compiler will point to every place that needs a decision. When you care about only one variant, `if let` or `let … else` says so.

Avoid:

```rust
enum Role { Admin, Editor, Guest }

fn can_write(role: Role) -> bool {
    match role {
        Role::Guest => false,
        _ => true,
    }
}
```

- `_ => true,`: Add a Viewer role and it can write

Prefer:

```rust
enum Role { Admin, Editor, Guest }

fn can_write(role: Role) -> bool {
    match role {
        Role::Admin | Role::Editor => true,
        Role::Guest => false,
    }
}
```

- `Role::Admin | Role::Editor => true,`: Add a role and this stops compiling until you decide

See also:
- API-08 Leave room for public types to grow

Sources:
- Google: [Don’t omit patterns on non_exhaustive enums when matching](https://google.github.io/styleguide/rustguide.html#dont-omit-patterns-on-non_exhaustive-enums-when-matching)
- Google: [Prefer pattern matching over check-then-unwrap](https://google.github.io/styleguide/rustguide.html#prefer-pattern-matching-over-check-then-unwrap)

## API-10 Check for breaking changes before you publish

Level: Should
Checked by: `cargo semver-checks`

Cargo gives your users every release it considers compatible, often without them asking. If one of those breaks their build, they find out before you do. Some breaks are easy to miss: a new private field can take `Send` away from a public type, and a new variant breaks every exhaustive `match`. Run the check before each release. If it finds a break you mean to keep, raise the major version, or the middle number while you're still at 0.x.

Avoid:

```rust
use std::rc::Rc;

// Released as 1.4.1. Version 1.4.0 had no `cache`.
pub struct Client {
    base: String,
    cache: Rc<str>,
}
```

- `cache: Rc<str>`: Private, yet Client is no longer Send, so callers that spawn stop compiling

Prefer:

```bash
cargo semver-checks
cargo publish --dry-run
```

- `semver-checks`: Compares your public API with the last release
- `--dry-run`: Packs and builds the crate, and uploads nothing

Note: A clean result isn't proof. The tool can't compare types yet, so it misses a parameter that changes from `String` to `i64`. Read the changes to your public API as well.

See also:
- API-08 Leave room for public types to grow
- DEP-05 Make features additive, and turn on only what you use

Sources:
- Cargo: [SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html)

## API-11 Don't use `Deref` to imitate inheritance

Level: Should

`Deref` is for smart pointers such as `Box` and `Arc`. The compiler applies it without being asked, so a type that derefs to its "parent" is accepted wherever the parent is. It isn't inheritance either: the parent's methods never see your type. Hold the other type in a field, and write out the few methods you want to pass on.

Avoid:

```rust
use std::ops::Deref;

struct User { id: u32 }
struct Admin { user: User }

impl Deref for Admin {
    type Target = User;
    fn deref(&self) -> &User { &self.user }
}

fn delete(user: &User) -> u32 { user.id }

delete(&admin); // Compiles.
```

- `type Target = User;`: An admin now counts as a user everywhere, and nothing says so
- `delete(&admin);`: Was deleting an admin meant to be allowed?

Prefer:

```rust
struct User { id: u32 }
struct Admin { user: User }

impl Admin {
    fn as_user(&self) -> &User { &self.user }
}

fn delete(user: &User) -> u32 { user.id }

delete(admin.as_user());
```

- `as_user(&self)`: Someone has to ask for it by name
- `delete(admin.as_user());`: A reviewer can see what's being deleted

Exceptions: Implement `Deref` when your type really is a pointer to one value it owns or borrows, as `Box`, `Arc` and `String` are.

See also:
- AI-04 Ask for Rust, not a translation into Rust

Sources:
- Rust project C-DEREF: [Only smart pointers implement `Deref` and `DerefMut`](https://rust-lang.github.io/api-guidelines/predictability.html#only-smart-pointers-implement-deref-and-derefmut-c-deref)

