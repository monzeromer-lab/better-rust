# Ownership and traits
slug: ownership
lead: Let one thing own each value, and let the standard traits behave the way everyone expects.
group: design

## OWN-01 Prefer one owner to `Rc` and `Arc`
level: should
sources: google:avoid-rc-and-arc, microsoft:M-AVOID-WRAPPERS, microsoft:M-SERVICES-CLONE
related: OWN-05

Shared ownership is often a sign that the design hasn't decided who owns what. Try passing a reference, moving the value, or storing an index into a collection first.

### Avoid
```rust
use std::rc::Rc;

fn print_title(title: Rc<String>) {
    println!("{title}");
}
# print_title(Rc::new("a".into()));
```
> `Rc<String>` Every caller now needs an Rc, only to print

### Prefer
```rust
fn print_title(title: &str) {
    println!("{title}");
}
# print_title("a");
```
> `&str` Borrows, which is all that printing needs

### Except
Use `Arc` when threads really do share something, or when every other design would be harder to follow. Keep it out of public signatures.

### Differs
Microsoft recommends that long-lived service types, such as a database client, be cheap to `Clone` through an internal `Arc`. The `Arc` stays hidden inside the type, so the two rules agree.

## OWN-02 Don't clone to quiet the borrow checker
level: should
sources: google:prefer-borrows-over-deep-copies, api:C-CALLER-CONTROL

A clone you don't need costs time, and it also creates a second copy that can drift from the first. Borrow for a shorter time, or split the struct. No lint catches this reliably, so look for it in review.

### Avoid
```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    let lines = order.lines.clone();
    order.total = lines.iter().sum();
}
# let mut o = Order { lines: vec![1, 2], total: 0 }; refresh(&mut o); assert_eq!(o.total, 3);
```
> `order.lines.clone()` Copies every line to read it once

### Prefer
```rust
struct Order { lines: Vec<u32>, total: u32 }

fn refresh(order: &mut Order) {
    order.total = order.lines.iter().sum();
}
# let mut o = Order { lines: vec![1, 2], total: 0 }; refresh(&mut o); assert_eq!(o.total, 3);
```
> `order.lines.iter()` Two different fields, so the borrow checker is happy

### Except
Clone when you need an independent copy, or when the borrowed version would be much harder to read.

## OWN-03 Derive comparison traits
level: should
enforce: clippy::derive_ord_xor_partial_ord, clippy::derived_hash_with_manual_eq
sources: anssi:LANG-CMP-DERIVE, anssi:LANG-CMP-INV, anssi:LANG-CMP-DEFAULTS, google:use-derive-if-possible

Sorting, maps and schedulers assume that your ordering is consistent, and the compiler doesn't check that it is. Deriving gets it right. If you must write `Ord` yourself, define only `cmp`, and have `partial_cmp` call it.

### Prefer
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
# assert!(Job { priority: 9, id: 2 } < Job { priority: 1, id: 1 });
```
> `other.priority.cmp(&self.priority)` Reversed on purpose, as the comment above says
> `Some(self.cmp(other))` Calls cmp, so the two orderings can't disagree

### Note
A derived order follows the order in which fields and variants are declared. Reordering them changes how values sort.

## OWN-04 Never panic in `Drop`
level: must
sources: anssi:LANG-DROP-NO-PANIC, api:C-DTOR-FAIL, anssi:LANG-DROP

A panic in `drop` while another panic is unwinding aborts the process, and whatever was left to clean up stays as it was. If cleanup can fail, offer an explicit `close()` that returns a `Result`, and have `Drop` do its best as a fallback.

### Prefer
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
# Journal { out: Some(Vec::new()) }.close().unwrap();
```
> `pub fn close(mut self)` The only place a caller can see the error
> `#[expect(` ERR-08 forbids this, so the exception gives its reason

## OWN-05 Break reference cycles with `Weak`
level: must
sources: anssi:MEM-MUT-REC-RC, anssi:LANG-DROP-NO-CYCLE, anssi:MEM-NO-LEAK

Two `Rc`s that point at each other are never freed and their destructors never run. Rust counts that as safe, but a long-running service still runs out of memory. Own in one direction and use `Weak` for the way back, or store nodes in a `Vec` and link them by index.

### Prefer
```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
# let root = Rc::new(Node { parent: RefCell::default(), children: RefCell::default() });
# let leaf = Rc::new(Node { parent: RefCell::new(Rc::downgrade(&root)), children: RefCell::default() });
# root.children.borrow_mut().push(Rc::clone(&leaf));
# assert_eq!(Rc::strong_count(&root), 1);
# assert!(leaf.parent.borrow().upgrade().is_some());
```
> `Weak<Node>` Doesn't keep the parent alive, so the tree can be freed

### Differs
ANSSI goes further and rules out combining reference-counted recursion with interior mutability at all, which forbids this rule's example. In high-assurance code, use indices into a `Vec`.

## OWN-06 Implement the standard trait, not a look-alike method
level: should
enforce: clippy::should_implement_trait, clippy::wrong_self_convention
sources: google:implement-known-standard-library-traits-instead-of-custom-methods, api:C-CONV-TRAITS, microsoft:M-FROM-ERROR

`impl FromStr` makes `"…".parse()` work, `impl From` makes `?` and `.into()` work, and `impl Display` gives you `to_string()`. A custom `from_string` gives you none of that.

### Prefer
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
# assert!("loud".parse::<Level>().is_err());
# assert_eq!("info".parse(), Ok(Level::Info));
```
> `impl FromStr for Level` This is what makes "warn".parse() work

### Note
The error is a `String` to keep the example short. ERR-05 shows what a library should return.
