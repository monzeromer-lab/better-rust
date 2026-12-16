# DEP-03 Vet a crate before you add it, and record that you did

Level: Should
Checked by: `cargo vet`

Ask whether you need it, who maintains it, how much `unsafe` it contains, and what its build script does. Keep the answer in the repository. Mozilla's `cargo vet` tracks audits and lets you import those of other organisations. Chromium sends every new crate through a third-party review.

Prefer:

```bash
cargo tree --edges normal --depth 2
cargo vet
```

- `cargo tree`: Shows what else the crate would bring in
- `cargo vet`: Fails if a crate has no recorded audit or exemption

Where sources differ: ANSSI makes vetting direct dependencies mandatory and recommends it for transitive ones. Treat this rule as a "must" when you build something security-critical.

See also:
- DEP-02 Check for known vulnerabilities on every build

Sources:
- ANSSI LIBS-VETTING-DIRECT: [Validation of Direct Third-Party Dependencies](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-DIRECT)
- ANSSI LIBS-VETTING-TRANSITIVE: [Validation of Transitive Third-Party Dependencies](https://anssi-fr.github.io/rust-guide/libraries.html#LIBS-VETTING-TRANSITIVE)
- Mozilla: [cargo vet](https://mozilla.github.io/cargo-vet/)
- Chromium (Google): [Importing new third-party crates](https://chromium.googlesource.com/chromium/src.git/+/main/third_party/rust/README-importing-new-crates.md)
