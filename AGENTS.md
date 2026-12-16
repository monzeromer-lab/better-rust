<!-- The core of WebFluent 8.1.0, written by `wf init`. The whole reference, a file a section: .agents/skills/writing-webfluent/references/language.md. A newer wf brings a newer one. -->

# WebFluent

This project is written in WebFluent, a typed language that compiles `.wf`
files to a static site, a single-page app, a PDF or a slide deck. This file
is the short version: the grammar, ten idioms, the five most common
mistakes and the commands to run. The full reference is in the skill under
`.agents/skills/writing-webfluent/` (also in `.claude/skills/`). Pages go in
`src/pages/`, components in `src/components/`, stores in `src/stores/`,
tests in `tests/`, and static files in `public/`.

## Dev loop

```bash
wf serve              # Dev server on localhost:3000, live reload, error overlay
wf check              # Report all diagnostics; write nothing
wf explain T06        # Explain a diagnostic code: meaning, example, fix
wf fix --dry-run      # Show the fixes the compiler can apply
wf fmt                # Format sources
wf test               # Run the tests under tests/
wf build              # Compile to build/
wf inspect /route     # Print a page as text: headings, links, controls, errors
wf verify             # Load every page in headless Chrome; fail on errors
wf components Button  # A component's props, events, slots and parts
```

After each change: `wf check`, then `wf test`. Before saying a page works,
`wf build` and `wf verify`. Fix a finding rather than deleting the code it
is about.

## Grammar summary

- A file declares `page Name(path: "/x", title: "…") { … }`,
  `component Name(_ first: String, other: Bool = false) { … }` or
  `store Name { … }`. Names of declarations are capitalised.
- Inside: `state x = 0` (changes), `derived y = x * 2` (computed),
  `action go(n: Number) { … }` (does things), `persist z = ""` (kept).
- A page or component reads a store after `use Name`, as `Name.member`.
  Only members the store declares exist.
- An element is capitalised: its first argument positional, the rest
  `name: value`, flags after a dot (`Button("Save").primary`), children in
  a block, handlers as `on click { … }`.
- `if … { } else { }`, `for item in list by item.id { }`, `match` for an
  enum or a resource.
- A string splices `{expression}`; `t("key")` is a translation.
- Commas separate arguments, never statements; a `style { }` block is CSS.

## Ten idioms

A list with an empty state:

```wf
type Todo { id: String, title: String }

store Todos { state items: [Todo] = [] }

page List(path: "/todos", title: "Todos") {
    use Todos
    if Todos.items.length == 0 {
        Text("Nothing to do.")
    } else {
        for item in Todos.items by item.id {
            Text(item.title)
        }
    }
}
```

A field checked as it is typed:

```wf
page Signup(path: "/signup", title: "Sign up") {
    state email = ""
    derived wrong = email != "" && !email.includes("@")
    Input(bind: email, label: "Email address").email
    if wrong {
        Text("Enter an email address.")
    }
}
```

A store action that waits for the network:

```wf
type Account { name: String }

store Profile {
    state name = ""
    state failed = false

    action load() {
        let me: Account! = await http.get("/api/me")
        match me {
            .ok(m) { name = m.name }
            .err(_) { failed = true }
        }
    }
}
```

A route with a parameter:

```wf
page Post(path: "/posts/:slug", slug: String, title: "{slug}") {
    Heading(slug).h1
}
```

A class that follows state:

```wf
component Tab(_ label: String, active: Bool = false) {
    Button(label, class: if active { "tab on" } else { "tab" })
}
```

A component that says something happened:

```wf
component Choice(_ label: String) {
    event pick(label: String)
    Button(label) { on click { emit pick(label) } }
}

page Picker(path: "/pick", title: "Pick") {
    state picked = ""
    Choice("First") { on pick(l) { picked = l } }
    Text("Picked: {picked}")
}
```

A component that places what its caller gives it:

```wf
component Panel(_ title: String) {
    Card {
        Heading(title).h3
        children
    }
}

page Keys(path: "/keys", title: "Keys") {
    Panel("Keys") { Text("Rotate every 90 days.") }
}
```

A value worked out from a store:

```wf
type Deploy { id: String, service: String, status: String }

store Deploys {
    state items: [Deploy] = []
    derived live = items.filter(d => d.status == "live").length
}

page Live(path: "/live", title: "Live") {
    use Deploys
    Text("{Deploys.live} live")
}
```

A choice kept across visits:

```wf
store Prefs { persist scheme = "light" }

page Theme(path: "/theme", title: "Theme") {
    use Prefs
    Button("Switch theme") {
        on click { Prefs.scheme = if Prefs.scheme == "light" { "dark" } else { "light" } }
    }
}
```

One arm per case of an enum:

```wf
enum Tone { calm, loud }

component Banner(tone: Tone = .calm) {
    match tone {
        .calm { Text("All is well.") }
        .loud { Text("Look here!") }
    }
}
```

## Common mistakes

- **T06, a member the store does not have** (`Cart.total` for `sum`): read
  the store before you call one; never guess a name.
- **C02, a prop the component does not declare**: read its entry in the
  registry first.
- **X05, `use` of a store nothing declares**, and **T13, a name nothing
  declares**: a store or a value is named exactly as it is declared, with
  its capital.
- **E002, a syntax error**: a comma between two statements, a brace left
  open, a `.flag` before the call's parentheses close. Arguments are
  separated by commas; statements by new lines.
- **T17, an async result used before it is awaited**: an action that
  fetches is awaited where its result is read.

`wf explain CODE` prints a code's meaning and its fix.

## Where to read more

Read only the file the task needs; each stays in your context.

| Task | File under `.agents/skills/writing-webfluent/` |
|---|---|
| Pages, components, state, stores, data, styling: the core | [references/core.md](.agents/skills/writing-webfluent/references/core.md) |
| How good WebFluent is written; review checklist | [references/code-quality.md](.agents/skills/writing-webfluent/references/code-quality.md) |
| Lists, forms, services, routes, dialogs, settings, shortcuts | [references/recipes.md](.agents/skills/writing-webfluent/references/recipes.md) |
| Themes, dark mode, `style { }`, CSS files, responsive layout, RTL | [references/styling.md](.agents/skills/writing-webfluent/references/styling.md) |
| Tests, fakes, `wf verify`, CI | [references/testing.md](.agents/skills/writing-webfluent/references/testing.md) |
| A diagnostic you don't understand | [references/diagnostics.md](.agents/skills/writing-webfluent/references/diagnostics.md) |
| PDFs, slide decks, server rendering | [references/documents.md](.agents/skills/writing-webfluent/references/documents.md) |
| Desktop and mobile apps (Tauri, Electron) | [references/tauri-apps.md](.agents/skills/writing-webfluent/references/tauri-apps.md) |
| Any language section: the index | [references/language.md](.agents/skills/writing-webfluent/references/language.md) |

The compiler answers too: `wf components Name`, `wf explain CODE`,
`wf scope FILE:LINE`, `wf config schema`.
