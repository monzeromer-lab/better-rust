# API-09 Match every variant of your own enums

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
