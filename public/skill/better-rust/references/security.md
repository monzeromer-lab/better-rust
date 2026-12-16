# Secrets and untrusted input

Memory safety doesn't stop leaked keys, injected commands, stolen files or exhausted memory.

## SEC-01 Keep secrets out of `Debug`, `Display` and logs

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

## SEC-02 Wipe secrets from memory when you're done

Level: Should

Freed memory keeps its contents until something overwrites it, and the compiler may remove a plain "set to zero" because nothing reads the result. Use the `zeroize` crate, which is written so the write survives. Don't rely on `Drop` alone for this: it doesn't run on abort, in a reference cycle, or after `mem::forget`. Wipe explicitly at the end of the critical step as well.

Prefer:

```rust
use zeroize::{Zeroize, Zeroizing};

let mut key = Zeroizing::new([7u8; 32]);
// … use the key …
key.zeroize(); // Now, not whenever `key` goes out of scope.
assert_eq!(*key, [0u8; 32]);
```

- `Zeroizing::new`: Wipes the key on drop, even if you forget

Where sources differ: This was rule R23 in ANSSI's 2020 PDF. The current web edition no longer has it. It's kept here at a lower level, because the risk hasn't gone away.

See also:
- SEC-01 Keep secrets out of `Debug`, `Display` and logs
- SEC-05 Don't leak on purpose

Sources:
- ANSSI (2020 PDF) R23: [Zero out memory of sensitive data after use](https://cyber.gouv.fr/sites/default/files/2020/06/anssi-guide-programming_rules_to_develop_secure_applications_with_rust-v1.0.pdf)
- ANSSI LANG-DROP-SEC: [Do not rely only on Drop to ensure security](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-SEC)
- zeroize: [zeroize crate](https://docs.rs/zeroize/latest/zeroize/)

## SEC-03 Never build a shell command from input

Level: Must

Passing a string to `sh -c` lets a file name like `x; rm -rf ~` become a command. `Command` passes each argument separately and starts no shell, so input stays data. Put `--` before user values so that one starting with a dash isn't read as an option.

Avoid:

```rust
fn list(dir: &str) -> std::io::Result<std::process::Output> {
    Command::new("sh").arg("-c").arg(format!("ls {dir}")).output()
}
```

- `format!("ls {dir}")`: A folder called "; rm -rf ~" runs as a command

Prefer:

```rust
fn list(dir: &str) -> std::io::Result<std::process::Output> {
    Command::new("ls").arg("--").arg(dir).output()
}
```

- `.arg("--")`: Nothing after this is read as an option
- `.arg(dir)`: Passed as one argument, with no shell to interpret it

See also:
- SEC-07 Never join a path from input without checking it
- SEC-08 Bind values in SQL, never format them in

Sources:
- CISA and the FBI: [Eliminating OS command injection vulnerabilities](https://www.cisa.gov/resources-tools/resources/secure-design-alert-eliminating-os-command-injection-vulnerabilities)
- Safety-Critical Rust Consortium gui_a3PpM90Fppwh: [Prevent OS command injection](https://coding-guidelines.arewesafetycriticalyet.org/coding-guidelines/program-structure-and-compilation/index.html)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)

## SEC-04 Put a limit on everything you read

Level: Must

A length field from the network is a request for memory. Cap sizes before you allocate, cap nesting depth before you recurse, and treat going over the limit as an ordinary error. Test the case that's one over.

Avoid:

```rust
use std::io::{self, Read};

fn read_frame(mut input: impl Read) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len)?;
    let mut body = vec![0; u32::from_be_bytes(len) as usize]; // Up to 4 GiB.
    input.read_exact(&mut body)?;
    Ok(body)
}
```

- `u32::from_be_bytes(len) as usize`: The sender picks how much memory you allocate

Prefer:

```rust
use std::io::{self, Read};

const MAX_FRAME: u32 = 64 * 1024;

fn read_frame(mut input: impl Read) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len);
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("frame of {len} bytes, limit is {MAX_FRAME}"),
        ));
    }
    let mut body = vec![0; len as usize];
    input.read_exact(&mut body)?;
    Ok(body)
}
```

- `if len > MAX_FRAME`: Checked before any memory is set aside

See also:
- ERR-02 Never `unwrap` data that came from outside the process
- CON-05 Bound every queue
- TEST-04 Fuzz anything that parses untrusted bytes
- PERF-02 Reserve space when you know the size

Sources:
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)
- ANSSI LANG-LIMIT-PANIC: [Limit panic use](https://anssi-fr.github.io/rust-guide/errors.html#LANG-LIMIT-PANIC)
- Cloudflare: [Cloudflare outage on November 18, 2025](https://blog.cloudflare.com/18-november-2025-outage/)

## SEC-05 Don't leak on purpose

Level: Must
Checked by: `clippy::mem_forget`

`mem::forget` skips the destructor, so locks stay held, files stay open and secrets stay in memory. `Box::leak` and `ManuallyDrop` carry the same risk more visibly. If you use `ManuallyDrop`, release the value yourself on every path.

Prefer:

```toml
[lints.clippy]
mem_forget = "deny"
```

- `mem_forget = "deny"`: Forgetting a value skips its Drop, and whatever Drop was wiping or closing

Note: Leaking one value for the whole life of a program is common in applications, and ANSSI's rule doesn't allow it. `std::sync::LazyLock` or `OnceLock` usually does the same job without a leak.

See also:
- SEC-02 Wipe secrets from memory when you're done

Sources:
- ANSSI MEM-FORGET: [Do not use mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET)
- ANSSI MEM-LEAK: [Do not use leak function](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-LEAK)
- ANSSI MEM-FORGET-LINT: [Use clippy lint to detect use of mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET-LINT)
- ANSSI MEM-MANUALLYDROP: [Do release value wrapped in ManuallyDrop](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-MANUALLYDROP)

## SEC-06 Keep the default hasher for untrusted keys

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

## SEC-07 Never join a path from input without checking it

Level: Must

`join` doesn't keep you inside the folder you started from. If the second part is absolute it replaces the first, and `..` climbs out. The safest name is one you make up: store the file under a random id and keep the user's name in a database. If you must use their name, accept only plain parts.

Avoid:

```rust
use std::path::{Path, PathBuf};

fn upload(name: &str) -> PathBuf {
    Path::new("/srv/uploads").join(name)
}
```

- `.join(name)`: Given "/etc/passwd", this returns /etc/passwd

Prefer:

```rust
use std::path::{Component, Path, PathBuf};

fn upload(name: &str) -> Option<PathBuf> {
    let name = Path::new(name);
    let plain = name.components().all(|part| matches!(part, Component::Normal(_)));
    let empty = name.components().next().is_none();
    (plain && !empty).then(|| Path::new("/srv/uploads").join(name))
}
```

- `Component::Normal(_)`: Refuses "..", an absolute path and a Windows drive

Note: This checks the text of the path, not the disk. A symbolic link inside the folder can still lead out of it, so don't let users create links there.

See also:
- SEC-03 Never build a shell command from input

Sources:
- CISA and the FBI: [Eliminating directory traversal vulnerabilities in software](https://www.cisa.gov/resources-tools/resources/secure-design-alert-eliminating-directory-traversal-vulnerabilities-software)
- Rust standard library: [Path::join](https://doc.rust-lang.org/std/path/struct.Path.html#method.join)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)

## SEC-08 Bind values in SQL, never format them in

Level: Must

A value pasted into a query becomes part of the query. Give the database the SQL and the values separately, and it treats the values as data whatever they contain. Don't try to clean the input instead: CISA and the FBI call that brittle and often possible to bypass. Every common Rust database crate can bind values.

Avoid:

```rust
use rusqlite::{Connection, Result};

fn count(db: &Connection, name: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM users WHERE name = '{name}'");
    db.query_row(&sql, [], |row| row.get(0))
}
```

- `'{name}'`: Given x' OR '1'='1, this counts every user

Prefer:

```rust
use rusqlite::{Connection, Result};

fn count(db: &Connection, name: &str) -> Result<i64> {
    let sql = "SELECT COUNT(*) FROM users WHERE name = ?1";
    db.query_row(sql, [name], |row| row.get(0))
}
```

- `?1`: A place for the value, which the query can't be changed through
- `[name]`: Sent beside the SQL, not inside it

Note: Table and column names can't be bound. If a user picks one, look it up in a fixed list.

See also:
- SEC-03 Never build a shell command from input

Sources:
- CISA and the FBI: [Eliminating SQL injection vulnerabilities in software](https://www.cisa.gov/resources-tools/resources/secure-design-alert-eliminating-sql-injection-vulnerabilities-software)
- NIST PW.5.1: [Follow secure coding practices, starting with validating all inputs](https://csrc.nist.gov/pubs/sp/800/218/final)

