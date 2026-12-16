# Working with AI agents
slug: agents-code
lead: What helps an agent write correct Rust is what helps a new colleague: strict types, good docs and fast checks.
group: agents

## AI-01 Make the codebase easy to get right
level: should
sources: microsoft:M-DESIGN-FOR-AI

An agent knows common patterns well and your project not at all. Idiomatic APIs, documented modules, examples that run and strong types all close that gap. The compiler then rejects many wrong guesses straight away, with an error the agent can read.

## AI-02 Give the agent the checks, not only the rules
level: must
sources: microsoft:M-STATIC-VERIFICATION, microsoft:M-DESIGN-FOR-AI, nist:PW.7.2

Put the exact commands in `AGENTS.md`, and require them to pass before work counts as finished. A rule with a lint behind it is followed. A rule in prose is followed most of the time.

### Prefer
```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --locked
cargo deny check
```
> `-D warnings` A warning fails the run, so it can't be skipped
> `--locked` Fails if Cargo.lock would have to change

## AI-03 Review generated code as if a stranger sent it
level: must
sources: nist:PW.7.2, anssi:DENV-AUTOFIX, chromium:unsafe

Look hardest where the compiler can't help: `unsafe` and its `SAFETY:` comments, new dependencies, `unwrap` on outside data, silenced lints, and tests that only restate the code. A confident `SAFETY:` comment is a claim, not evidence. Run Miri.

## AI-04 Ask for Rust, not a translation into Rust
level: should
sources: microsoft:M-RUST-SHAPED

Ported code tends to keep its old shape: class hierarchies as traits, `Rc<RefCell<…>>` everywhere, exceptions as panics. Keep the domain logic and rebuild the structure around ownership, enums and `Result`.

### Avoid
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
# withdraw(Rc::new(RefCell::new(Account { balance: 5 })), 3);
```
> `Rc<RefCell<Account>>` An object reference from another language
> `panic!("InsufficientFundsException");` An exception by another name, and the signature doesn't mention it

### Prefer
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
# let mut a = Account { balance: 5 };
# assert_eq!(a.withdraw(7), Err(InsufficientFunds { short_by: 2 }));
# assert_eq!(a.withdraw(5), Ok(()));
```
> `&mut self` The compiler makes sure nobody else is changing it
> `short_by: amount - self.balance` The caller can show how much is missing

## AI-05 Keep the agent's notes out of the docs
level: should
sources: microsoft:M-NO-META-DESIGN-DOCUMENTATION

Documentation describes what the code is now. Design diaries, tables of rules that were applied and "I chose X because" belong in the pull request. Left in the crate, they go stale and waste the next reader's attention.
