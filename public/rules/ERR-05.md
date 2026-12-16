# ERR-05 Give a library its own error types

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
