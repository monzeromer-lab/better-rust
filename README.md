# Better Rust

Rules for writing Rust, each linked to the government or company guideline it
comes from. One set of source files makes a website for people and plain text
for AI agents.

## Read it

The site is at https://monzeromer.dev/better-rust/. To run it yourself:

```bash
wf serve
```

Then open the address it prints.

A push to `main` runs every check and then publishes the site. The workflow is
`.github/workflows/pages.yml`. The address is in `webfluent.app.json`, as
`base_path` and `site_url`.

## Change a rule

The rules are in `content/`. Don't edit `src/data/` or the generated files in
`public/`: the next run overwrites them.

| To change | Edit |
|---|---|
| A rule | `content/chapters/*.md` |
| What a source is | `content/sources.toml` |
| A source's link and title | `content/citations.json` |
| The files on the setup page | `content/setup/` |

To put a remark under a line of an example, name the code and say what's worth
knowing about it, straight after the block:

````markdown
### Avoid
```rust
raw.parse().unwrap()
```
> `unwrap()` A typo in the input stops the whole program
````

The code has to be in the example exactly once, or the next step stops and
says which rule is wrong.

A rule can also have `### Except` (when it doesn't apply), `### Note` and
`### Differs` (where sources disagree). List a lint under `optional:` instead
of `enforce:` if `content/setup/lints.toml` leaves it off. Put the ids of rules
worth reading next under `related:`. Both pages get the link, so list each pair
once.

Then regenerate the data and the agent files:

```bash
cd tools/guide && cargo run
```

It stops if a rule cites something `citations.json` doesn't have, or if a
citation is no longer used.

## Check it

From `tools/guide`. The tests compile all but two of the Rust
examples, and run most of them. They also copy the setup files into new projects and run Clippy there.

```bash
cargo run -- --check && cargo test && cargo clippy --all-targets -- -D warnings
```

From the top folder. `wf check` gives one warning, V03, about the highlighted
code. It's expected: `tools/guide/src/highlight.rs` escapes that HTML.

```bash
wf check && wf test && wf build && wf verify
```

## Publish it

`wf build` writes a static site to `build/`. Any static host can serve it.

## Licence

You can reuse all of this, including in commercial work.

| What | Licence |
|---|---|
| The words: the rules, the pages and the agent files | [CC BY 4.0](LICENSE-CONTENT) |
| The code: the site, `tools/`, the Rust examples and the files in `content/setup/` | [MIT](LICENSE) |

If you reuse the words, give credit, link to the licence and say if you changed
anything. This is enough:

> From Better Rust by Monzer Omer, https://monzeromer.dev/better-rust/, CC BY 4.0

Some files come from elsewhere and keep their own licence: the fonts in
`public/fonts/` (SIL Open Font License 1.1), and WebFluent's agent files,
`AGENTS.md`, `.agents/` and `.claude/skills/` (MPL 2.0). The guidelines we link to belong to
their publishers.
