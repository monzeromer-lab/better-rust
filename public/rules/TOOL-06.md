# TOOL-06 Read automatic fixes before you commit them

Level: Must

`cargo fix` and `cargo clippy --fix` can change what a program does, and so can an AI agent. Run them on a clean working tree, read the diff, and run the tests.

Prefer:

```bash
git diff --quiet && cargo clippy --fix
git diff
cargo test
```

- `git diff --quiet`: Stops if you have unstaged edits, so the diff shows only the fixes

See also:
- AI-03 Review generated code as if a stranger sent it

Sources:
- ANSSI DENV-AUTOFIX: [Manually check automatic fixes](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-AUTOFIX)
- Microsoft M-DESIGN-FOR-AI: [Design with AI use in mind](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-DESIGN-FOR-AI)
