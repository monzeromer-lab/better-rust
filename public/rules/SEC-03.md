# SEC-03 Never build a shell command from input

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
