# Ownership and traits

Let one thing own each value, and let the standard traits behave the way everyone expects.

## OWN-01 Prefer one owner to `Rc` and `Arc`

Level: Should

Shared ownership is often a sign that the design hasn't decided who owns what. Try passing a reference, moving the value, or storing an index into a collection first.

Avoid:

```rust
use std::rc::Rc;

fn print_title(title: Rc<String>) {
    println!("{title}");
}
```

- `Rc<String>`: Every caller now needs an Rc, only to print

Prefer:

```rust
fn print_title(title: &str) {
    println!("{title}");
}
```

- `&str`: Borrows, which is all that printing needs

Exceptions: Use `Arc` when threads really do share something, or when every other design would be harder to follow. Keep it out of public signatures.

Where sources differ: Microsoft recommends that long-lived service types, such as a database client, be cheap to `Clone` through an internal `Arc`. The `Arc` stays hidden inside the type, so the two rules agree.

See also:
- OWN-05 Break reference cycles with `Weak`

Sources:
- Google: [Avoid Rc and Arc](https://google.github.io/styleguide/rustguide.html#avoid-rc-and-arc)
- Microsoft M-AVOID-WRAPPERS: [Avoid smart pointers and wrappers in APIs](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-AVOID-WRAPPERS)
- Microsoft M-SERVICES-CLONE: [Services are Clone](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-SERVICES-CLONE)

## OWN-02 Don't clone to quiet the borrow checker

Level: Should

A clone you don't need costs time, and it also creates a second copy that can drift from the first. Borrow for a shorter time, or split the struct. No lint catches this reliably, so look for it in review.

Avoid:

```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    let lines = order.lines.clone();
    order.total = lines.iter().sum();
}
```

- `order.lines.clone()`: Copies every line to read it once

Prefer:

```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    order.total = order.lines.iter().sum();
}
```

- `order.lines.iter()`: Two different fields, so the borrow checker is happy

Exceptions: Clone when you need an independent copy, or when the borrowed version would be much harder to read.

Sources:
- Google: [Prefer borrows over deep copies](https://google.github.io/styleguide/rustguide.html#prefer-borrows-over-deep-copies)
- Rust project C-CALLER-CONTROL: [Caller decides where to copy and place data](https://rust-lang.github.io/api-guidelines/flexibility.html#caller-decides-where-to-copy-and-place-data-c-caller-control)

## OWN-03 Derive comparison traits

Level: Should
Checked by: `clippy::derive_ord_xor_partial_ord`, `clippy::derived_hash_with_manual_eq`

Sorting, maps and schedulers assume that your ordering is consistent, and the compiler doesn't check that it is. Deriving gets it right. If you must write `Ord` yourself, define only `cmp`, and have `partial_cmp` call it.

Prefer:

```rust
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
struct Job { priority: u8, id: u32 }

// Written by hand because high priority sorts first.
impl Ord for Job {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority).then(self.id.cmp(&other.id))
    }
}

impl PartialOrd for Job {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

- `other.priority.cmp(&self.priority)`: Reversed on purpose, as the comment above says
- `Some(self.cmp(other))`: Calls cmp, so the two orderings can't disagree

Note: A derived order follows the order in which fields and variants are declared. Reordering them changes how values sort.

Sources:
- ANSSI LANG-CMP-DERIVE: [Derive comparison traits when possible](https://anssi-fr.github.io/rust-guide/standard.html#LANG-CMP-DERIVE)
- ANSSI LANG-CMP-INV: [Respect the invariants of standard comparison traits](https://anssi-fr.github.io/rust-guide/standard.html#LANG-CMP-INV)
- ANSSI LANG-CMP-DEFAULTS: [Use the default method implementation of standard comparison traits](https://anssi-fr.github.io/rust-guide/standard.html#LANG-CMP-DEFAULTS)
- Google: [Use #[derive()] if possible](https://google.github.io/styleguide/rustguide.html#use-derive-if-possible)

## OWN-04 Never panic in `Drop`

Level: Must

A panic in `drop` while another panic is unwinding aborts the process, and whatever was left to clean up stays as it was. If cleanup can fail, offer an explicit `close()` that returns a `Result`, and have `Drop` do its best as a fallback.

Prefer:

```rust
use std::io::{self, Write};

pub struct Journal<W: Write> {
    out: Option<W>,
}

impl<W: Write> Journal<W> {
    /// Flushes and closes. Call this if you need to know that it worked.
    pub fn close(mut self) -> io::Result<()> {
        match self.out.take() {
            Some(mut out) => out.flush(),
            None => Ok(()),
        }
    }
}

impl<W: Write> Drop for Journal<W> {
    fn drop(&mut self) {
        if let Some(out) = &mut self.out
            && let Err(e) = out.flush()
        {
            // Not `eprintln!`, which panics if stderr is closed.
            #[expect(clippy::let_underscore_must_use, reason = "drop has nobody to tell")]
            let _ = writeln!(io::stderr(), "journal not flushed: {e}");
        }
    }
}
```

- `pub fn close(mut self)`: The only place a caller can see the error
- `#[expect(`: ERR-08 forbids this, so the exception gives its reason

Sources:
- ANSSI LANG-DROP-NO-PANIC: [Do not panic in Drop implementation](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-NO-PANIC)
- Rust project C-DTOR-FAIL: [Destructors never fail](https://rust-lang.github.io/api-guidelines/dependability.html#destructors-never-fail-c-dtor-fail)
- ANSSI LANG-DROP: [Justify Drop implementation](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP)

## OWN-05 Break reference cycles with `Weak`

Level: Must

Two `Rc`s that point at each other are never freed and their destructors never run. Rust counts that as safe, but a long-running service still runs out of memory. Own in one direction and use `Weak` for the way back, or store nodes in a `Vec` and link them by index.

Prefer:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
```

- `Weak<Node>`: Doesn't keep the parent alive, so the tree can be freed

Where sources differ: ANSSI goes further and rules out combining reference-counted recursion with interior mutability at all, which forbids this rule's example. In high-assurance code, use indices into a `Vec`.

See also:
- OWN-01 Prefer one owner to `Rc` and `Arc`

Sources:
- ANSSI MEM-MUT-REC-RC: [Avoid cyclic reference counted pointers](https://anssi-fr.github.io/rust-guide/standard.html#MEM-MUT-REC-RC)
- ANSSI LANG-DROP-NO-CYCLE: [Do not allow cycles of reference-counted Drop](https://anssi-fr.github.io/rust-guide/standard.html#LANG-DROP-NO-CYCLE)
- ANSSI MEM-NO-LEAK: [No memory leak](https://anssi-fr.github.io/rust-guide/unsafe/memory.html#MEM-NO-LEAK)

## OWN-06 Implement the standard trait, not a look-alike method

Level: Should
Checked by: `clippy::should_implement_trait`, `clippy::wrong_self_convention`

`impl FromStr` makes `"…".parse()` work, `impl From` makes `?` and `.into()` work, and `impl Display` gives you `to_string()`. A custom `from_string` gives you none of that.

Prefer:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Level { Info, Warn }

impl FromStr for Level {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "info" => Ok(Self::Info),
            "warn" => Ok(Self::Warn),
            other => Err(format!("unknown level {other:?}")),
        }
    }
}

assert_eq!("warn".parse(), Ok(Level::Warn));
```

- `impl FromStr for Level`: This is what makes "warn".parse() work

Note: The error is a `String` to keep the example short. ERR-05 shows what a library should return.

See also:
- ERR-05 Give a library its own error types

Sources:
- Google: [Implement known standard library traits instead of custom methods](https://google.github.io/styleguide/rustguide.html#implement-known-standard-library-traits-instead-of-custom-methods)
- Rust project C-CONV-TRAITS: [Conversions use the standard traits From, AsRef, AsMut](https://rust-lang.github.io/api-guidelines/interoperability.html#conversions-use-the-standard-traits-from-asref-asmut-c-conv-traits)
- Microsoft M-FROM-ERROR: [Canonical error conversion uses `From`, not `map_err`](https://microsoft.github.io/rust-guidelines/guidelines/libs/ux/index.html#M-FROM-ERROR)

