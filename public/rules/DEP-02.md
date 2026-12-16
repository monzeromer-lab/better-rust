# DEP-02 Check for known vulnerabilities on every build

Level: Must
Checked by: `cargo deny check advisories`

`cargo audit` and `cargo deny` compare your lock file with the RustSec advisory database. Run one in CI and also on a daily schedule, since an advisory can appear when your code hasn't changed.

Prefer:

```bash
cargo deny check advisories
```

- `advisories`: Compares your Cargo.lock with the RustSec database

Where sources differ: ANSSI and Microsoft name `cargo-audit`. `cargo-deny` reads the same database and can also check licences, sources and duplicate versions, so either one meets the rule.

See also:
- DEP-03 Vet a crate before you add it, and record that you did
- DEP-04 Update on a schedule

Sources:
- ANSSI LIBS-AUDIT: [Check for security vulnerability reports on dependencies (cargo-audit)](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-AUDIT)
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)
- NIST PW.4.4: [Verify acquired components throughout their life cycles](https://csrc.nist.gov/pubs/sp/800/218/final)
