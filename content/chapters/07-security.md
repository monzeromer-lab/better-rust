# Secrets and untrusted input
slug: security
lead: Memory safety doesn't stop leaked keys, injected commands or exhausted memory.
group: safe

## SEC-01 Keep secrets out of `Debug`, `Display` and logs
level: must
sources: microsoft:M-PUBLIC-DEBUG, microsoft:M-PUBLIC-DISPLAY, microsoft:M-LOG-STRUCTURED

A derived `Debug` prints every field, and sooner or later someone logs the struct. Give each secret its own type with a `Debug` that hides the value, and test that it does.

### Avoid
```rust
#[derive(Debug)]
struct Login {
    user: String,
    password: String,
}
```
> `password: String,` Printed in full by the derived Debug above

### Prefer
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
> `f.write_str("Password(…)")` Every log line and panic message goes through here

## SEC-02 Wipe secrets from memory when you're done
level: should
sources: anssi-pdf:R23, anssi:LANG-DROP-SEC, zeroize:docs

Freed memory keeps its contents until something overwrites it, and the compiler may remove a plain "set to zero" because nothing reads the result. Use the `zeroize` crate, which is written so the write survives. Don't rely on `Drop` alone for this: it doesn't run on abort, in a reference cycle, or after `mem::forget`. Wipe explicitly at the end of the critical step as well.

### Prefer
```rust
use zeroize::{Zeroize, Zeroizing};

let mut key = Zeroizing::new([7u8; 32]);
// … use the key …
key.zeroize(); // Now, not whenever `key` goes out of scope.
assert_eq!(*key, [0u8; 32]);
```
> `Zeroizing::new` Wipes the key on drop, even if you forget

### Differs
This was rule R23 in ANSSI's 2020 PDF. The current web edition no longer has it. It's kept here at a lower level, because the risk hasn't gone away.

## SEC-03 Never build a shell command from input
level: must
sources: scrc:gui_a3PpM90Fppwh, nist:PW.5.1

Passing a string to `sh -c` lets a file name like `x; rm -rf ~` become a command. `Command` passes each argument separately and starts no shell, so input stays data. Put `--` before user values so that one starting with a dash isn't read as an option.

### Avoid
```rust,no_run
# use std::process::Command;
fn list(dir: &str) -> std::io::Result<std::process::Output> {
    Command::new("sh").arg("-c").arg(format!("ls {dir}")).output()
}
```
> `format!("ls {dir}")` A folder called "; rm -rf ~" runs as a command

### Prefer
```rust,no_run
# use std::process::Command;
fn list(dir: &str) -> std::io::Result<std::process::Output> {
    Command::new("ls").arg("--").arg(dir).output()
}
```
> `.arg("--")` Nothing after this is read as an option
> `.arg(dir)` Passed as one argument, with no shell to interpret it

## SEC-04 Put a limit on everything you read
level: must
sources: nist:PW.5.1, anssi:LANG-LIMIT-PANIC, cloudflare:outage-2025-11-18

A length field from the network is a request for memory. Cap sizes before you allocate, cap nesting depth before you recurse, and treat going over the limit as an ordinary error. Test the case that's one over.

### Avoid
```rust
use std::io::{self, Read};

fn read_frame(mut input: impl Read) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len)?;
    let mut body = vec![0; u32::from_be_bytes(len) as usize]; // Up to 4 GiB.
    input.read_exact(&mut body)?;
    Ok(body)
}
# assert_eq!(read_frame(&[0, 0, 0, 1, 9][..]).unwrap(), [9]);
```
> `u32::from_be_bytes(len) as usize` The sender picks how much memory you allocate

### Prefer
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
# assert_eq!(read_frame(&[0, 0, 0, 1, 9][..]).unwrap(), [9]);
# assert!(read_frame(&[0, 1, 0, 1][..]).is_err());
```
> `if len > MAX_FRAME` Checked before any memory is set aside

## SEC-05 Don't leak on purpose
level: must
enforce: clippy::mem_forget
sources: anssi:MEM-FORGET, anssi:MEM-LEAK, anssi:MEM-FORGET-LINT, anssi:MEM-MANUALLYDROP

`mem::forget` skips the destructor, so locks stay held, files stay open and secrets stay in memory. `Box::leak` and `ManuallyDrop` carry the same risk more visibly. If you use `ManuallyDrop`, release the value yourself on every path.

### Prefer
```toml
[lints.clippy]
mem_forget = "deny"
```
> `mem_forget = "deny"` Forgetting a value skips its Drop, and whatever Drop was wiping or closing

### Note
Leaking one value for the whole life of a program is common in applications, and ANSSI's rule doesn't allow it. `std::sync::LazyLock` or `OnceLock` usually does the same job without a leak.

## SEC-06 Keep the default hasher for untrusted keys
level: must
sources: microsoft:M-FAST-HASHER, std:hashmap

The standard `HashMap` is seeded randomly so that an attacker can't pick keys that all collide and stall your server. Faster hashers such as `FxHash` drop that protection. Use them only for keys your own program creates, and only after measuring.

### Prefer
```rust
use std::collections::HashMap;

// Header names come from the client: keep the default hasher.
let mut headers: HashMap<String, String> = HashMap::new();
# headers.insert("host".into(), "a".into());
```
> `HashMap::new()` Randomly seeded, so an attacker can't choose keys that collide
