# API-03 Use an enum where a `bool` would be unclear

Level: Should
Checked by: `clippy::fn_params_excessive_bools`, `clippy::struct_excessive_bools`

`open(path, true, false)` can't be read without looking it up. An enum names the choice where the call is made and leaves room for a third option. Clippy's lints only speak up above three `bool`s, so look out for the first one yourself.

Avoid:

```rust
fn render(text: &str, escape: bool) -> String {
render("<b>", false);
```

- `false`: False what? The reader has to open the function

Prefer:

```rust
#[derive(Debug, Clone, Copy)]
enum Markup {
    Escape,
    Trust,
}

fn render(text: &str, markup: Markup) -> String {
    match markup {
        Markup::Escape => text.replace('<', "&lt;"),
        Markup::Trust => text.to_owned(),
    }
}
```

- `markup: Markup`: A call now reads render(text, Markup::Escape)

Sources:
- Google: [Prefer enum over bool in APIs](https://google.github.io/styleguide/rustguide.html#prefer-enum-over-bool-in-apis)
- Rust project C-CUSTOM-TYPE: [Arguments convey meaning through types, not bool or Option](https://rust-lang.github.io/api-guidelines/type-safety.html#arguments-convey-meaning-through-types-not-bool-or-option-c-custom-type)
