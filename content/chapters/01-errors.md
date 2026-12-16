# Errors and panics
slug: errors
lead: Return errors the caller can act on. Panic only when the program itself is wrong.
group: correct

## ERR-01 Return `Result` for anything that can fail at runtime
level: must
enforce: clippy::unwrap_used
sources: microsoft:M-PANIC-ON-BUG, google:reporting-errors, anssi:LANG-LIMIT-PANIC, linux:coding-guidelines

I/O, parsing, network replies and anything a user typed can fail while your code is correct. Those failures belong in the return type, where the caller has to deal with them. Use `Option` when the only useful answer is "there isn't one".

### Avoid
```rust,should_panic
fn read_port(raw: &str) -> u16 {
    raw.parse().unwrap()
}
# read_port("http");
```
> `raw.parse().unwrap()` A typo in the input stops the whole program

### Prefer
```rust
use std::num::ParseIntError;

fn read_port(raw: &str) -> Result<u16, ParseIntError> {
    raw.trim().parse()
}
# assert_eq!(read_port(" 8080 "), Ok(8080));
# assert!(read_port("http").is_err());
```
> `Result<u16, ParseIntError>` The caller can see that this can fail, and how

## ERR-02 Never `unwrap` data that came from outside the process
level: must
enforce: clippy::unwrap_used
sources: cloudflare:outage-2025-11-18, anssi:LANG-LIMIT-PANIC-SRC, microsoft:M-PANIC-IS-STOP
related: ERR-01, SEC-04

Config files, database rows and feature files count as outside data even when your own systems write them. On 18 November 2025 a generated file at Cloudflare exceeded a hard-coded limit, an `unwrap()` on the resulting `Err` panicked, and a large part of its network returned 5xx errors. Decide what the program does with bad input: reject it and keep the last good value, or fail with a message.

### Avoid
```rust,should_panic
const MAX_FEATURES: usize = 200;

fn load(names: &[String]) -> Vec<String> {
    let checked: Result<_, String> = if names.len() > MAX_FEATURES {
        Err("too many features".into())
    } else {
        Ok(names.to_vec())
    };
    checked.unwrap()
}
# load(&vec![String::new(); 201]);
```
> `checked.unwrap()` One name over the limit and the whole process stops

### Prefer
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
# let mut f = Features { active: vec!["a".into()] };
# assert!(f.reload(vec![String::new(); 201]).is_err());
# assert_eq!(f.active, ["a"]);
```
> `return Err(format!("{} features, limit is {MAX_FEATURES}", names.len()));` The caller hears what was wrong
> `self.active = names;` Replaced only once the new set has passed

### Note
The error is a `String` to keep the example short. ERR-05 shows what a library should return.

## ERR-03 Panic on bugs, not on bad input
level: should
enforce: clippy::missing_panics_doc
sources: microsoft:M-PANIC-ON-BUG, microsoft:M-PANIC-IS-STOP, google:reporting-errors, anssi:LANG-LIMIT-PANIC

A broken invariant inside your own code is a bug. Returning an error for it hands the caller something they can't act on, so stop instead. Better still, choose types that make the bad state impossible to build. Document every panic a caller can trigger under `# Panics`.

### Prefer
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
# assert_eq!(split(10, 3), [4, 3, 3]);
```
> `# Panics` The caller is told before they make the mistake
> `(total {total})` The value that helps you find the bug

### Differs
ANSSI's 2020 PDF banned every function that can panic (R14). Its current edition allows a panic when the function's usage conditions have been violated, which is the position taken here. It still says that a library should never use anything that can panic. In high-assurance code, follow that stricter advice and return an error.

## ERR-04 Say why with `expect`, and put values in assertions
level: should
enforce: clippy::unwrap_used
sources: google:prefer-expect-over-unwrap, google:use-context-strings-to-clarify-assertions, microsoft:M-PANIC-MESSAGE

When a panic really can't happen, write down why. The message is for whoever reads the crash log after it happened anyway. State the reason or the actual values. Don't repeat the condition.

### Avoid
```rust
let mut parts = "a,b".split(',');
let first = parts.next().unwrap();
# assert_eq!(first, "a");
```
> `parts.next().unwrap()` Why can't this fail? The reader has to work it out

### Prefer
```rust
let mut parts = "a,b".split(',');
let first = parts.next().expect("split always yields at least one item");
# assert_eq!(first, "a");
```
> `"split always yields at least one item"` The reason it can't fail, where you'll see it if it does

## ERR-05 Give a library its own error types
level: should
sources: microsoft:M-ERRORS-CANONICAL-STRUCTS, anssi:LANG-ERRWRAP, api:C-GOOD-ERR
related: ERR-06, OWN-06

A library's error is part of its API. Implement `std::error::Error` and `Display`, keep the type `Send + Sync + 'static`, and expose the cause through `source()`. Prefer one error per situation over a single enum for the whole crate, so a function's signature says what can actually go wrong in it.

### Prefer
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
# let e = read_config(Path::new("/no/such")).unwrap_err();
# assert_eq!(e.to_string(), "could not read config /no/such");
# assert!(error::Error::source(&e).is_some());
```
> `path: PathBuf,` Says which file, which io::Error doesn't
> `Some(&self.source)` Keeps the original error for whoever logs it

### Differs
Microsoft asks for situation-specific structs that also capture a backtrace, and accepts a single error type in a simple crate. ANSSI recommends one `Error` type per crate that wraps every possible error. Either is sound. Structs scale better as a crate grows.

## ERR-06 Use `anyhow` in applications, not in libraries
level: consider
sources: microsoft:M-APP-ERROR, anssi:LANG-ERRWRAP

An application mostly reports errors, so one catch-all type with context is enough. A library's callers need to tell failures apart, and a catch-all type takes that away. Pick one application-level error crate and stay with it.

### Prefer
```rust
use anyhow::Context;

fn port_from(text: &str) -> anyhow::Result<u16> {
    text.trim()
        .parse()
        .with_context(|| format!("PORT must be a number from 0 to 65535, got {text:?}"))
}
# assert!(port_from("http").unwrap_err().to_string().contains("http"));
```
> `.with_context(` Adds what you were doing to the parser's own message

### Differs
ANSSI advises against catch-all error wrappers in complex systems as well as in libraries. Microsoft allows them in applications. For a security-critical application, follow ANSSI.

## ERR-07 Don't use `catch_unwind` as error handling
level: must
sources: microsoft:M-PANIC-CONTINUATION, google:dont-call-paniccatch_unwind, anssi:FFI-NOPANIC
related: FFI-07

A caught panic can leave half-updated state behind, and it isn't caught at all when the program is built with `panic = "abort"`.

### Avoid
```rust
let outcome = std::panic::catch_unwind(|| "x".parse::<u8>().unwrap());
let value = outcome.unwrap_or(0);
# assert_eq!(value, 0);
```
> `catch_unwind` Still prints the panic, and can't catch it if the build aborts on panic

### Prefer
```rust
let value = "x".parse::<u8>().unwrap_or(0);
# assert_eq!(value, 0);
```
> `.unwrap_or(0)` The same answer without a panic

### Except
There are two legitimate uses: stopping a panic at an `extern "C"` boundary (see FFI-07), and letting a server finish its other requests before it restarts.

## ERR-08 Never discard a `Result` silently
level: must
enforce: unused_must_use, clippy::let_underscore_must_use, clippy::map_err_ignore
sources: anssi:errors, google:must_use-on-functions

An ignored error becomes a mystery later. Propagate it, handle it, or log it. Mark your own functions `#[must_use]` when dropping the return value is always a mistake.

### Avoid
```rust,no_run
let _ = std::fs::remove_file("session.lock");
```
> `let _ =` If the lock is still there, nobody finds out

### Prefer
```rust,no_run
use std::{fs, io};

fn unlock() -> io::Result<()> {
    match fs::remove_file("session.lock") {
        // Already gone is the state we wanted.
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
```
> `io::ErrorKind::NotFound` The one failure that doesn't matter, by name
> `other => other,` Every other failure reaches the caller

### Except
An error that truly can't matter may be dropped, with the reason beside it. OWN-04 has an example.
