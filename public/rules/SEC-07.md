# SEC-07 Never join a path from input without checking it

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
