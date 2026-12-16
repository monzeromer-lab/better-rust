# API-10 Check for breaking changes before you publish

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
