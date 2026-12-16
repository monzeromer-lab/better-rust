# API-11 Don't use `Deref` to imitate inheritance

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
