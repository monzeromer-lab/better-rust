# Secrets and untrusted input

Memory safety doesn't stop leaked keys, injected commands or exhausted memory.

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

Sources:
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

Sources:
- ANSSI MEM-FORGET: [Do not use mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET)
- ANSSI MEM-LEAK: [Do not use leak function](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-LEAK)
- ANSSI MEM-FORGET-LINT: [Use clippy lint to detect use of mem::forget](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-FORGET-LINT)
- ANSSI MEM-MANUALLYDROP: [Do release value wrapped in ManuallyDrop](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-MANUALLYDROP)

## SEC-06 Keep the default hasher for untrusted keys

Level: Must

The standard `HashMap` is seeded randomly so that an attacker can't pick keys that all collide and stall your server. Faster hashers such as `FxHash` drop that protection. Use them only for keys your own program creates, and only after measuring.

Prefer:

```rust
use std::collections::HashMap;

// Header names come from the client: keep the default hasher.
let mut headers: HashMap<String, String> = HashMap::new();
```

- `HashMap::new()`: Randomly seeded, so an attacker can't choose keys that collide

Sources:
- Microsoft M-FAST-HASHER: [Use a fast hasher where possible](https://microsoft.github.io/rust-guidelines/guidelines/performance/index.html#M-FAST-HASHER)
- Rust standard library: [HashMap: resistance against HashDoS attacks](https://doc.rust-lang.org/std/collections/struct.HashMap.html)

