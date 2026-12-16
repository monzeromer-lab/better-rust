# Better Rust: the rules in brief

Levels: MUST means breaking the rule risks undefined behaviour, a security hole, an outage, lost data or a build nobody can reproduce. SHOULD means follow it unless you can say why not. CONSIDER means weigh it up.

When two rules pull apart, the first of these wins: sound, correct, secure, clear, fast.

Each rule names the lint or command that checks it, if there is one. The full rule lists its exceptions.

## Errors and panics

- ERR-01 MUST: Return `Result` for anything that can fail at runtime (`clippy::unwrap_used`)
- ERR-02 MUST: Never `unwrap` data that came from outside the process (`clippy::unwrap_used`)
- ERR-03 SHOULD: Panic on bugs, not on bad input (`clippy::missing_panics_doc`)
- ERR-04 SHOULD: Say why with `expect`, and put values in assertions (`clippy::unwrap_used`)
- ERR-05 SHOULD: Give a library its own error types
- ERR-06 CONSIDER: Use `anyhow` in applications, not in libraries
- ERR-07 MUST: Don't use `catch_unwind` as error handling
- ERR-08 MUST: Never discard a `Result` silently (`unused_must_use`, `clippy::let_underscore_must_use`, `clippy::map_err_ignore`)

## Unsafe code

- UNS-01 MUST: Forbid unsafe code unless the crate needs it (`unsafe_code = "forbid"`)
- UNS-02 MUST: Put a `SAFETY:` comment on every unsafe block (`clippy::undocumented_unsafe_blocks`)
- UNS-03 MUST: Document the contract of every `unsafe fn` (`clippy::missing_safety_doc`, `unsafe_op_in_unsafe_fn`)
- UNS-04 MUST: Wrap unsafe code in a safe API that can't be misused
- UNS-05 SHOULD: Keep unsafe blocks small (`clippy::multiple_unsafe_ops_per_block`)
- UNS-06 MUST: Run Miri on all unsafe code (`cargo +nightly miri test`)
- UNS-07 SHOULD: Don't implement `Send` or `Sync` by hand
- UNS-08 MUST: Never create uninitialised values (`clippy::uninit_assumed_init`, `clippy::uninit_vec`)
- UNS-09 SHOULD: Use `unsafe` only to mean undefined behaviour

## Numbers and indexing

- NUM-01 MUST: Say what happens on overflow
- NUM-02 SHOULD: Turn overflow checks on in release builds
- NUM-03 SHOULD: Convert with `From` and `TryFrom`, not `as` (`clippy::cast_possible_truncation`, `clippy::cast_sign_loss`, `clippy::cast_lossless`)
- NUM-04 SHOULD: Use `get` or iterators instead of unchecked indexing
- NUM-05 SHOULD: Rule out a bad divisor before you divide

## Types and API design

- API-01 SHOULD: Give distinct things distinct types
- API-02 SHOULD: Check once, in the constructor
- API-03 SHOULD: Use an enum where a `bool` would be unclear (`clippy::fn_params_excessive_bools`, `clippy::struct_excessive_bools`)
- API-04 SHOULD: Borrow the most general type you can (`clippy::ptr_arg`, `clippy::borrowed_box`)
- API-05 SHOULD: Implement the common traits (`missing_debug_implementations`)
- API-06 CONSIDER: Use a builder once optional settings pile up (`clippy::too_many_arguments`)
- API-07 SHOULD: Reach for concrete types, then generics, then `dyn`
- API-08 CONSIDER: Leave room for public types to grow
- API-09 SHOULD: Match every variant of your own enums (`clippy::wildcard_enum_match_arm`)
- API-10 SHOULD: Check for breaking changes before you publish (`cargo semver-checks`)
- API-11 SHOULD: Don't use `Deref` to imitate inheritance

## Ownership and traits

- OWN-01 SHOULD: Prefer one owner to `Rc` and `Arc`
- OWN-02 SHOULD: Don't clone to quiet the borrow checker
- OWN-03 SHOULD: Derive comparison traits (`clippy::derive_ord_xor_partial_ord`, `clippy::derived_hash_with_manual_eq`)
- OWN-04 MUST: Never panic in `Drop`
- OWN-05 MUST: Break reference cycles with `Weak`
- OWN-06 SHOULD: Implement the standard trait, not a look-alike method (`clippy::should_implement_trait`, `clippy::wrong_self_convention`)

## Concurrency and async

- CON-01 SHOULD: Don't carry on with data behind a poisoned lock
- CON-02 MUST: Don't hold a lock across `.await` (`clippy::await_holding_lock`, `clippy::await_holding_refcell_ref`)
- CON-03 MUST: Keep blocking work off the async runtime
- CON-04 SHOULD: Make public types and futures `Send`
- CON-05 SHOULD: Bound every queue
- CON-06 SHOULD: Let the application own threads and global state
- CON-07 SHOULD: Take locks in one fixed order
- CON-08 MUST: Know what's lost when a future is dropped
- CON-09 SHOULD: Put a time limit on every wait for the outside world

## Secrets and untrusted input

- SEC-01 MUST: Keep secrets out of `Debug`, `Display` and logs
- SEC-02 SHOULD: Wipe secrets from memory when you're done
- SEC-03 MUST: Never build a shell command from input
- SEC-04 MUST: Put a limit on everything you read
- SEC-05 MUST: Don't leak on purpose (`clippy::mem_forget`)
- SEC-06 MUST: Keep the default hasher for untrusted keys
- SEC-07 MUST: Never join a path from input without checking it
- SEC-08 MUST: Bind values in SQL, never format them in

## Foreign function interface

- FFI-01 SHOULD: Split bindings from the safe wrapper
- FFI-02 SHOULD: Generate the bindings (`improper_ctypes`, `improper_ctypes_definitions`)
- FFI-03 MUST: Pass only C-compatible types (`improper_ctypes_definitions`)
- FFI-04 MUST: Never take a Rust `enum`, `bool` or reference from C
- FFI-05 MUST: Check every foreign pointer before you use it (`clippy::not_unsafe_ptr_arg_deref`)
- FFI-06 MUST: Free memory on the side that allocated it
- FFI-07 MUST: Stop panics at the boundary

## Dependencies

- DEP-01 MUST: Commit `Cargo.lock` (`cargo build --locked`)
- DEP-02 MUST: Check for known vulnerabilities on every build (`cargo deny check advisories`)
- DEP-03 SHOULD: Vet a crate before you add it, and record that you did (`cargo vet`)
- DEP-04 SHOULD: Update on a schedule (`cargo update --dry-run`)
- DEP-05 SHOULD: Make features additive, and turn on only what you use (`cargo hack check --feature-powerset`)
- DEP-06 SHOULD: Share versions and lints across the workspace

## Toolchain and lints

- TOOL-01 MUST: Build releases with a pinned stable toolchain
- TOOL-02 MUST: Run Clippy on every change and fail on warnings (`cargo clippy --all-targets --all-features -- -D warnings`)
- TOOL-03 SHOULD: Format with `rustfmt` and stop discussing it (`cargo fmt --check`)
- TOOL-04 SHOULD: Silence a lint with `#[expect]` and a reason (`clippy::allow_attributes`, `clippy::allow_attributes_without_reason`)
- TOOL-05 SHOULD: Keep build settings in files, not in the environment
- TOOL-06 MUST: Read automatic fixes before you commit them
- TOOL-07 SHOULD: Start new crates on the latest edition

## Testing

- TEST-01 SHOULD: Test through the public API
- TEST-02 SHOULD: Test properties, not copies of the code
- TEST-03 SHOULD: Make time, files and the network replaceable
- TEST-04 SHOULD: Fuzz anything that parses untrusted bytes (`cargo +nightly fuzz run parse`)
- TEST-05 SHOULD: Keep test helpers out of production builds

## Names and documentation

- DOC-01 SHOULD: Follow Rust's naming conventions exactly (`nonstandard_style`, `clippy::wrong_self_convention`)
- DOC-02 SHOULD: Choose names that say something
- DOC-03 SHOULD: Document every public item in the standard layout (`clippy::missing_errors_doc`, `clippy::missing_panics_doc`)
- DOC-04 SHOULD: Comment the reason, not the code
- DOC-05 SHOULD: Give each public item one path
- DOC-06 SHOULD: Use macros last

## Performance

- PERF-01 SHOULD: Measure before you optimise
- PERF-02 SHOULD: Reserve space when you know the size
- PERF-03 SHOULD: Choose clear iteration over clever chains
- PERF-04 SHOULD: Keep logging out of hot loops

## Working with AI agents

- AI-01 SHOULD: Make the codebase easy to get right
- AI-02 MUST: Give the agent the checks, not only the rules
- AI-03 MUST: Review generated code as if a stranger sent it
- AI-04 SHOULD: Ask for Rust, not a translation into Rust
- AI-05 SHOULD: Keep the agent's notes out of the docs

Text by Monzer Omer, CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Code examples and setup files, MIT. From https://github.com/monzeromer-lab/better-rust
