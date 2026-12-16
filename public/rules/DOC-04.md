# DOC-04 Comment the reason, not the code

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
