# Working with AI agents

What helps an agent write correct Rust is what helps a new colleague: strict types, good docs and fast checks.

## AI-01 Make the codebase easy to get right

Level: Should

An agent knows common patterns well and your project not at all. Idiomatic APIs, documented modules, examples that run and strong types all close that gap. The compiler then rejects many wrong guesses straight away, with an error the agent can read.

Sources:
- Microsoft M-DESIGN-FOR-AI: [Design with AI use in mind](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-DESIGN-FOR-AI)

## AI-02 Give the agent the checks, not only the rules

Level: Must

Put the exact commands in `AGENTS.md`, and require them to pass before work counts as finished. A lint can't be forgotten. A rule in prose can.

Prefer:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo deny check
```

- `-D warnings`: A warning fails the run, so it can't be skipped
- `--locked`: Fails if Cargo.lock would have to change

See also:
- TOOL-02 Run Clippy on every change and fail on warnings

Sources:
- Microsoft M-STATIC-VERIFICATION: [Use static verification](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-STATIC-VERIFICATION)
- Microsoft M-DESIGN-FOR-AI: [Design with AI use in mind](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-DESIGN-FOR-AI)
- NIST PW.7.2: [Review or analyse the code, and record the issues found](https://csrc.nist.gov/pubs/sp/800/218/final)

## AI-03 Review generated code as if a stranger sent it

Level: Must

Look hardest where the compiler can't help: `unsafe` and its `SAFETY:` comments, new dependencies, `unwrap` on outside data, silenced lints, and tests that only restate the code. A confident `SAFETY:` comment is a claim, not evidence. Run Miri.

See also:
- UNS-02 Put a `SAFETY:` comment on every unsafe block
- TOOL-06 Read automatic fixes before you commit them
- TEST-02 Test properties, not copies of the code

Sources:
- NIST PW.7.2: [Review or analyse the code, and record the issues found](https://csrc.nist.gov/pubs/sp/800/218/final)
- ANSSI DENV-AUTOFIX: [Manually check automatic fixes](https://anssi-fr.github.io/rust-guide/devenv.html#DENV-AUTOFIX)
- Chromium (Google): [Using unsafe code in first-party Chromium code](https://chromium.googlesource.com/chromium/src.git/+/main/docs/rust/unsafe.md)

## AI-04 Ask for Rust, not a translation into Rust

Level: Should

Ported code tends to keep its old shape: class hierarchies as traits, `Rc<RefCell<…>>` everywhere, exceptions as panics. Keep the domain logic and rebuild the structure around ownership, enums and `Result`.

Avoid:

```rust
use std::{cell::RefCell, rc::Rc};

struct Account { balance: i64 }
type AccountRef = Rc<RefCell<Account>>;

fn withdraw(account: AccountRef, amount: i64) {
    if account.borrow().balance < amount {
        panic!("InsufficientFundsException");
    }
    account.borrow_mut().balance -= amount;
}
```

- `Rc<RefCell<Account>>`: An object reference from another language
- `panic!("InsufficientFundsException");`: An exception by another name, and the signature doesn't mention it

Prefer:

```rust
#[derive(Debug, PartialEq)]
struct InsufficientFunds { short_by: u64 }

struct Account { balance: u64 }

impl Account {
    fn withdraw(&mut self, amount: u64) -> Result<(), InsufficientFunds> {
        match self.balance.checked_sub(amount) {
            Some(rest) => {
                self.balance = rest;
                Ok(())
            }
            None => Err(InsufficientFunds { short_by: amount - self.balance }),
        }
    }
}
```

- `&mut self`: The compiler makes sure nobody else is changing it
- `short_by: amount - self.balance`: The caller can show how much is missing

See also:
- API-11 Don't use `Deref` to imitate inheritance

Sources:
- Microsoft M-RUST-SHAPED: [Rust code solves Rust problems](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-RUST-SHAPED)

## AI-05 Keep the agent's notes out of the docs

Level: Should

Documentation describes what the code is now. Design diaries, tables of rules that were applied and "I chose X because" belong in the pull request. Left in the crate, they go stale and waste the next reader's attention.

See also:
- DOC-04 Comment the reason, not the code

Sources:
- Microsoft M-NO-META-DESIGN-DOCUMENTATION: [Avoid meta design documentation](https://microsoft.github.io/rust-guidelines/guidelines/ai/index.html#M-NO-META-DESIGN-DOCUMENTATION)

