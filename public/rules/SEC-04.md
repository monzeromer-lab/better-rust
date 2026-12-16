# SEC-04 Put a limit on everything you read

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
