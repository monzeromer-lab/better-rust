# SEC-01 Keep secrets out of `Debug`, `Display` and logs

Level: Must

A derived `Debug` prints every field, and sooner or later someone logs the struct. Give each secret its own type with a `Debug` that hides the value, and test that it does.

Avoid:

```rust
#[derive(Debug)]
struct Login {
    user: String,
    password: String,
}
```

- `password: String,`: Printed in full by the derived Debug above

Prefer:

```rust
use std::fmt;

pub struct Password(String);

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(…)")
    }
}

#[derive(Debug)]
struct Login {
    user: String,
    password: Password,
}

let login = Login { user: "ada".into(), password: Password("hunter2".into()) };
assert!(!format!("{login:?}").contains("hunter2"));
```

- `f.write_str("Password(…)")`: Every log line and panic message goes through here

See also:
- API-05 Implement the common traits
- SEC-02 Wipe secrets from memory when you're done
- PERF-04 Keep logging out of hot loops

Sources:
- Microsoft M-PUBLIC-DEBUG: [Public types are Debug](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-PUBLIC-DEBUG)
- Microsoft M-PUBLIC-DISPLAY: [Public types meant to be read are Display](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-PUBLIC-DISPLAY)
- Microsoft M-LOG-STRUCTURED: [Use structured logging with message templates](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-LOG-STRUCTURED)
