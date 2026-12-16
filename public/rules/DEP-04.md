# DEP-04 Update on a schedule

Level: Should
Checked by: `cargo update --dry-run`

Small, regular updates are easy to review. One large jump forced by a security fix isn't. Either update an outdated dependency or write down why you're staying on the old version.

Prefer:

```bash
cargo update --dry-run --verbose
cargo outdated --root-deps-only
```

- `--dry-run`: Shows what would change, and changes nothing

See also:
- DEP-02 Check for known vulnerabilities on every build

Sources:
- ANSSI LIBS-OUTDATED: [Check for outdated dependencies (cargo-outdated)](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-OUTDATED)
- NIST PW.4.4: [Verify acquired components throughout their life cycles](https://csrc.nist.gov/pubs/sp/800/218/final)
