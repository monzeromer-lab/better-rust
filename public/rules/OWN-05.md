# OWN-05 Break reference cycles with `Weak`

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
