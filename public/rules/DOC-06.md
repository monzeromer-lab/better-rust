# DOC-06 Use macros last

Level: Should

Try a function, then a generic function or a trait, then `macro_rules!`, and only then a procedural macro. Macros slow the build down, confuse editors and hide what code really runs.

Where sources differ: Drafts from the Safety-Critical Rust Consortium go further and propose avoiding procedural and declarative macros in safety-critical code.

Sources:
- Microsoft M-MACRO-LAST-RESORT: [Macros are a last resort](https://microsoft.github.io/rust-guidelines/guidelines/macros/index.html#M-MACRO-LAST-RESORT)
- Google: [Macros](https://google.github.io/styleguide/rustguide.html#macros)
- Microsoft M-EXAMPLE-OVER-PROC: [Prefer 'macros by example' over proc macros](https://microsoft.github.io/rust-guidelines/guidelines/macros/index.html#M-EXAMPLE-OVER-PROC)
