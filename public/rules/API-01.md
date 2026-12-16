# API-01 Give distinct things distinct types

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
