# Errors and panics

Return errors the caller can act on. Panic only when the program itself is wrong.

## ERR-01 Return `Result` for anything that can fail at runtime

Level: Must
Checked by: `clippy::unwrap_used`

I/O, parsing, network replies and anything a user typed can fail while your code is correct. Those failures belong in the return type, where the caller has to deal with them. Use `Option` when the only useful answer is "there isn't one".

Avoid:

```rust
fn read_port(raw: &str) -> u16 {
    raw.parse().unwrap()
}
```

- `raw.parse().unwrap()`: A typo in the input stops the whole program

Prefer:

```rust
use std::num::ParseIntError;

fn read_port(raw: &str) -> Result<u16, ParseIntError> {
    raw.trim().parse()
}
```

- `Result<u16, ParseIntError>`: The caller can see that this can fail, and how

See also:
- ERR-02 Never `unwrap` data that came from outside the process

Sources:
- Microsoft M-PANIC-ON-BUG: [Detected programming bugs are panics, not errors](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-ON-BUG)
- Google: [Reporting errors](https://google.github.io/styleguide/rustguide.html#reporting-errors)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)

## ERR-02 Never `unwrap` data that came from outside the process

Level: Must
Checked by: `clippy::unwrap_used`

Config files, database rows and feature files count as outside data even when your own systems write them. On 18 November 2025 a generated file at Cloudflare exceeded a hard-coded limit, an `unwrap()` on the resulting `Err` panicked, and a large part of its network returned 5xx errors. Decide what the program does with bad input: reject it and keep the last good value, or fail with a message.

Avoid:

```rust
const MAX_FEATURES: usize = 200;

fn load(names: &[String]) -> Vec<String> {
    let checked: Result<_, String> = if names.len() > MAX_FEATURES {
        Err("too many features".into())
    } else {
        Ok(names.to_vec())
    };
    checked.unwrap()
}
```

- `checked.unwrap()`: One name over the limit and the whole process stops

Prefer:

```rust
const MAX_FEATURES: usize = 200;

struct Features {
    active: Vec<String>,
}

impl Features {
    /// Replaces the active set, or keeps the old one if the new set is too large.
    fn reload(&mut self, names: Vec<String>) -> Result<(), String> {
        if names.len() > MAX_FEATURES {
            return Err(format!("{} features, limit is {MAX_FEATURES}", names.len()));
        }
        self.active = names;
        Ok(())
    }
}
```

- `return Err(format!("{} features, limit is {MAX_FEATURES}", names.len()));`: The caller hears what was wrong
- `self.active = names;`: Replaced only once the new set has passed

Note: The error is a `String` to keep the example short. ERR-05 shows what a library should return.

See also:
- ERR-01 Return `Result` for anything that can fail at runtime
- SEC-04 Put a limit on everything you read

Sources:
- Cloudflare: [Cloudflare outage on November 18, 2025](https://blog.cloudflare.com/18-november-2025-outage/)
- ANSSI LANG-LIMIT-PANIC-SRC: [Limit use of panic-ing functions](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC-SRC)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)

## ERR-03 Panic on bugs, not on bad input

Level: Should
Checked by: `clippy::missing_panics_doc`

A broken invariant inside your own code is a bug. Returning an error for it hands the caller something they can't act on, so stop instead. Better still, choose types that make the bad state impossible to build. Document every panic a caller can trigger under `# Panics`.

Prefer:

```rust
/// Splits `total` into `parts` near-equal shares.
///
/// # Panics
///
/// Panics if `parts` is zero, which is a bug in the caller.
fn split(total: u32, parts: u32) -> Vec<u32> {
    assert!(parts > 0, "split called with zero parts (total {total})");
    (0..parts).map(|i| total / parts + u32::from(i < total % parts)).collect()
}
```

- `# Panics`: The caller is told before they make the mistake
- `(total {total})`: The value that helps you find the bug

Where sources differ: ANSSI's 2020 PDF banned every function that can panic (R14). Its current edition allows a panic when the function's usage conditions have been violated, which is the position taken here. It still says that a library should never use anything that can panic. In high-assurance code, follow that stricter advice and return an error.

See also:
- CON-01 Don't carry on with data behind a poisoned lock
- DOC-03 Document every public item in the standard layout

Sources:
- Microsoft M-PANIC-ON-BUG: [Detected programming bugs are panics, not errors](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-ON-BUG)
- Microsoft M-PANIC-IS-STOP: [Panic means 'stop the program'](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-IS-STOP)
- Google: [Reporting errors](https://google.github.io/styleguide/rustguide.html#reporting-errors)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)

## ERR-04 Say why with `expect`, and put values in assertions

Level: Should
Checked by: `clippy::unwrap_used`

When a panic really can't happen, write down why. The message is for whoever reads the crash log after it happened anyway. State the reason or the actual values. Don't repeat the condition.

Avoid:

```rust
let mut parts = "a,b".split(',');
let first = parts.next().unwrap();
```

- `parts.next().unwrap()`: Why can't this fail? The reader has to work it out

Prefer:

```rust
let mut parts = "a,b".split(',');
let first = parts.next().expect("split always yields at least one item");
```

- `"split always yields at least one item"`: The reason it can't fail, where you'll see it if it does

Sources:
- Google: [Prefer expect over unwrap](https://google.github.io/styleguide/rustguide.html#prefer-expect-over-unwrap)
- Google: [Use context strings to clarify assertions](https://google.github.io/styleguide/rustguide.html#use-context-strings-to-clarify-assertions)
- Microsoft M-PANIC-MESSAGE: [Custom panics have a helpful message](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-MESSAGE)

## ERR-05 Give a library its own error types

Level: Should

A library's error is part of its API. Implement `std::error::Error` and `Display`, keep the type `Send + Sync + 'static`, and expose the cause through `source()`. Prefer one error per situation over a single enum for the whole crate, so a function's signature says what can actually go wrong in it.

Prefer:

```rust
use std::path::{Path, PathBuf};
use std::{error, fmt, fs, io};

#[derive(Debug)]
pub struct ReadConfigError {
    path: PathBuf,
    source: io::Error,
}

impl ReadConfigError {
    /// The file that could not be read.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl fmt::Display for ReadConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not read config {}", self.path.display())
    }
}

impl error::Error for ReadConfigError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(&self.source)
    }
}

pub fn read_config(path: &Path) -> Result<String, ReadConfigError> {
    fs::read_to_string(path).map_err(|source| ReadConfigError { path: path.into(), source })
}
```

- `path: PathBuf,`: Says which file, which io::Error doesn't
- `Some(&self.source)`: Keeps the original error for whoever logs it

Where sources differ: Microsoft asks for situation-specific structs that also capture a backtrace, and accepts a single error type in a simple crate. ANSSI recommends one `Error` type per crate that wraps every possible error. Either is sound. Structs scale better as a crate grows.

See also:
- ERR-06 Use `anyhow` in applications, not in libraries
- OWN-06 Implement the standard trait, not a look-alike method

Sources:
- Microsoft M-ERRORS-CANONICAL-STRUCTS: [Errors are canonical structs](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-ERRORS-CANONICAL-STRUCTS)
- ANSSI LANG-ERRWRAP: [Implement custom Error type wrapping all possible errors](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ERRWRAP)
- Rust project C-GOOD-ERR: [Error types are meaningful and well-behaved](https://rust-lang.github.io/api-guidelines/interoperability.html#error-types-are-meaningful-and-well-behaved-c-good-err)

## ERR-06 Use `anyhow` in applications, not in libraries

Level: Consider

An application mostly reports errors, so one catch-all type with context is enough. A library's callers need to tell failures apart, and a catch-all type takes that away. Pick one application-level error crate and stay with it.

Prefer:

```rust
use anyhow::Context;

fn port_from(text: &str) -> anyhow::Result<u16> {
    text.trim()
        .parse()
        .with_context(|| format!("PORT must be a number from 0 to 65535, got {text:?}"))
}
```

- `.with_context(`: Adds what you were doing to the parser's own message

Where sources differ: ANSSI advises against catch-all error wrappers in complex systems as well as in libraries. Microsoft allows them in applications. For a security-critical application, follow ANSSI.

See also:
- ERR-05 Give a library its own error types

Sources:
- Microsoft M-APP-ERROR: [Applications may use Anyhow or derivatives](https://microsoft.github.io/rust-guidelines/guidelines/apps/index.html#M-APP-ERROR)
- ANSSI LANG-ERRWRAP: [Implement custom Error type wrapping all possible errors](https://anssi-fr.github.io/rust-guide/errors.html#LANG-ERRWRAP)

## ERR-07 Don't use `catch_unwind` as error handling

Level: Must

A caught panic can leave half-updated state behind, and it isn't caught at all when the program is built with `panic = "abort"`.

Avoid:

```rust
let outcome = std::panic::catch_unwind(|| "x".parse::<u8>().unwrap());
let value = outcome.unwrap_or(0);
```

- `catch_unwind`: Still prints the panic, and can't catch it if the build aborts on panic

Prefer:

```rust
let value = "x".parse::<u8>().unwrap_or(0);
```

- `.unwrap_or(0)`: The same answer without a panic

Exceptions: There are two legitimate uses: stopping a panic at an `extern "C"` boundary (see FFI-07), and letting a server finish its other requests before it restarts.

See also:
- FFI-07 Stop panics at the boundary

Sources:
- Microsoft M-PANIC-CONTINUATION: [Panic continuation is last resort](https://microsoft.github.io/rust-guidelines/guidelines/correctness/index.html#M-PANIC-CONTINUATION)
- Google: [Don’t call panic::catch_unwind](https://google.github.io/styleguide/rustguide.html#dont-call-paniccatch_unwind)
- ANSSI FFI-NOPANIC: [Handle panic! correctly in FFI](https://anssi-fr.github.io/rust-guide/unsafe/ffi.html#FFI-NOPANIC)

## ERR-08 Never discard a `Result` silently

Level: Must
Checked by: `unused_must_use`, `clippy::let_underscore_must_use`, `clippy::map_err_ignore`

An ignored error becomes a mystery later. Propagate it, handle it, or log it. Mark your own functions `#[must_use]` when dropping the return value is always a mistake.

Avoid:

```rust
let _ = std::fs::remove_file("session.lock");
```

- `let _ =`: If the lock is still there, nobody finds out

Prefer:

```rust
use std::{fs, io};

fn unlock() -> io::Result<()> {
    match fs::remove_file("session.lock") {
        // Already gone is the state we wanted.
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
```

- `io::ErrorKind::NotFound`: The one failure that doesn't matter, by name
- `other => other,`: Every other failure reaches the caller

Exceptions: An error that truly can't matter may be dropped, with the reason beside it. OWN-04 has an example.

Sources:
- ANSSI: [Error handling: a Result must be tested, never ignored](https://anssi-fr.github.io/rust-guide/errors.html)
- Google: [#[must_use] on functions](https://google.github.io/styleguide/rustguide.html#must_use-on-functions)

