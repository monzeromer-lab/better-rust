# SEC-06 Keep the default hasher for untrusted keys

Level: Must

The standard `HashMap` is seeded randomly so that an attacker can't pick keys that all collide and stall your server. Faster hashers such as `FxHash` drop that protection.

Prefer:

```rust
use std::collections::HashMap;

// Header names come from the client: keep the default hasher.
let mut headers: HashMap<String, String> = HashMap::new();
```

- `HashMap::new()`: Randomly seeded, so an attacker can't choose keys that collide

Exceptions: A faster hasher is fine for keys that only your own program creates, once you've measured that it helps.

Sources:
- Microsoft M-FAST-HASHER: [Use a fast hasher where possible](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-FAST-HASHER)
- Rust standard library: [HashMap: resistance against HashDoS attacks](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
