# Better Rust

Rules for writing Rust, each linked to the government or company guideline it
comes from. One set of source files makes a website for people and plain text
for AI agents.

## Read it

```bash
wf serve
```

Then open http://localhost:3000.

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

Then regenerate the data and the agent files:

```bash
cd tools/guide && cargo run
```

It stops if a rule cites something `citations.json` doesn't have, or if a
citation is no longer used.

## Check it

From `tools/guide`. The tests compile every Rust example, and run most of them.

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
