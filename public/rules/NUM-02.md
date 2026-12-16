# NUM-02 Turn overflow checks on in release builds

Level: Should

This catches the overflows nobody thought about: the program stops rather than carrying on with a wrong number. Leave `overflow-checks` and `debug-assertions` at their defaults in the `dev` and `test` profiles. If a hot loop pays too much for the check, use `wrapping_` there.

Prefer:

```toml
[profile.release]
overflow-checks = true
```

- `overflow-checks = true`: Off by default in release builds

Note: ANSSI documents this setting but doesn't require it. Recommending it for every release build is this guide's judgement.

See also:
- NUM-01 Say what happens on overflow

Sources:
- ANSSI LANG-ARITH: [Use appropriate arithmetic operations regarding potential overflows](https://anssi-fr.github.io/rust-guide/integer.html#LANG-ARITH)
- ANSSI DENV-CARGO-OPTS: [Keep default values for critical variables in cargo profiles](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-CARGO-OPTS)
