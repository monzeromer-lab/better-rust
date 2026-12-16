# OWN-03 Derive comparison traits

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
