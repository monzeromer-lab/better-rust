# TOOL-03 Format with `rustfmt` and stop discussing it

Level: Should
Checked by: `cargo fmt --check`

Formatted code gives smaller diffs and shorter reviews. Stay close to the defaults. Save `#[rustfmt::skip]` for tables and matrices that are aligned by hand.

Where sources differ: Google sets `max_width = 100`, which is also rustfmt's default. The Linux kernel uses the defaults unchanged.

Sources:
- ANSSI DENV-FORMAT: [Use Rust formatter (rustfmt)](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-FORMAT)
- Google: [Use the appropriate formatting tool](https://google.github.io/styleguide/rustguide.html#use-the-appropriate-formatting-tool)
- Linux kernel: [Rust coding guidelines](https://docs.kernel.org/rust/coding-guidelines.html)
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)
