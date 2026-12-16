# Content review: proposed changes

**Applied:** A to D, E1 to E5, F1 and F2. **Left for later:** E6, E7 and F3. The text below is the review
as it was written, before the changes. E2 and E5 have since found sources: the SEI CERT C standard and an
article by an Amazon engineer.

**What was reviewed:** all 89 rules with their examples, line notes and sources, the setup files, and
the text of the pages.

**How:** every lint a rule names was run against that rule's own "Avoid" example. The setup files were
tried on new projects. Claims were compared with the saved source texts, though not every citation was
re-read line by line. The replacement code in A4, A5 and E1 to E2 was compiled and run.

**The overall verdict:** the rules are sound, and I found no dangerous advice. The real problems are a
setup page that fails on a new project, "Checked by" lines that promise too much, and gaps in the
async and security chapters.

| Part | Proposals | My advice |
|---|---|---|
| A. Wrong or broken | 8 | Do all of these |
| B. Where we misreport a source | 7 | Do all of these |
| C. Levels that break our own definition | 4 | Do all of these |
| D. Rules to sharpen | 7 | Do all of these |
| E. New rules | 7 | E1 to E5 first |
| F. How rules are written | 3 | F1 and F2 |

---

## A. Wrong or broken

### A1. The setup files fail on a new project
Tested with `cargo new` and our files, unchanged:

- A new program fails Clippy, because `missing_docs` is on. Our own comment says "Libraries only".
- A new library fails on `missing_docs` and on `must_use_candidate`, which comes with `pedantic`.
- `cargo deny` fails with "unlicensed" until the package has `publish = false` or a licence.

**Change:** comment out `missing_docs` with "turn on for libraries", set `must_use_candidate = "allow"`,
and add a line about `publish = false` beside `deny.toml`. Then add a test that runs the setup files on a
new project, so this can't come back.

### A2. The setup contradicts ERR-03
ERR-03 says to `assert!` when there's a bug. The setup turns on `panic_in_result_fn`, which rejects
every `assert!` in a function that returns `Result`, including tests.

**Change:** remove that lint from the setup and from ERR-01.

### A3. CON-01's example doesn't show the problem
The "Avoid" example protects one integer, and its note says the total "may be half updated". A single
integer can't be.

**Change:** protect two values that must agree, such as a `count` and a `total`.

### A4. CON-03's example makes a false promise
It says the read task "is never aborted". Tokio's documentation says a blocking task that hasn't started
can be cancelled when the runtime shuts down, so this `expect` could panic.

**Change:**
```rust
async fn load() -> io::Result<String> {
    tokio::task::spawn_blocking(|| fs::read_to_string("big.json"))
        .await
        .map_err(io::Error::other)?
}
```
Also mention `tokio::fs::read_to_string`, which does this for you.

### A5. OWN-04's example breaks our own rules
Its `let _ = writeln!(…)` is what ERR-08 forbids, and our setup lints reject it.

**Change:** add `#[expect(clippy::let_underscore_must_use, reason = "drop has nobody to tell")]`. It then
also shows TOOL-04 in use.

### A6. Six rules name a lint that misses their own bad example

| Rule | Named lint | Change |
|---|---|---|
| UNS-05 | `multiple_unsafe_ops_per_block` | Use an example with two unsafe operations |
| API-03 | `fn_params_excessive_bools` | Say it only fires above three `bool`s |
| OWN-02 | `redundant_clone`, `needless_pass_by_value` | Say "no lint catches this reliably" |
| TEST-03 | `disallowed_methods` | Say it needs a list, and put one in `clippy.toml` |
| PERF-02 | `vec_init_then_push` | Remove it, as it doesn't see pushes in a loop |
| PERF-03 | `needless_range_loop`, `needless_collect` | Remove them, as they check something else |

### A7. Ten rules say "Checked by" a lint that our setup leaves off
UNS-07, NUM-01, NUM-04, NUM-05, API-08, API-09, OWN-02, CON-04, DOC-02 and PERF-03. A reader who copies
the setup will think these are checked.

**Change:** turn on `wildcard_enum_match_arm` (API-09) and list `string_slice` (NUM-04) with the optional
ones. On the rest, show "not in the setup file" beside the lint.

### A8. Exported C functions can't be called from C
FFI-04 to FFI-07 show `pub extern "C" fn` without `#[unsafe(no_mangle)]`, so C can't find them by name.
Only TOOL-07 mentions the attribute.

**Change:** add it to the examples, and explain it once in FFI-03. One small fix belongs here too: the
Sources page refers to a 'Checked by' *line*, which is now a section.

---

## B. Where we misreport a source

This guide's selling point is that it's honest about its sources, so these matter more than their size.

| # | Rule | Problem | Change |
|---|---|---|---|
| B1 | ERR-03 | We say ANSSI now agrees with us. It also says library crates should never use functions that can panic. | Add that to "Where sources differ" |
| B2 | DOC-02 | We cite Microsoft and Google together for "avoid abbreviations". Microsoft *prefers* them (`CallbackFn`). | Add "Where sources differ", and say we follow Google |
| B3 | API-04 | We cite Microsoft for `&str`. It recommends `impl AsRef<str>`. | Add "Where sources differ": `&str` is simpler and compiles once |
| B4 | CON-06 | The Google rule we cite is for Chromium only, and is about sequences instead of threads. | Remove that citation, or say it's Chromium's |
| B5 | TEST-02 | "The most common fault in generated tests" is our claim. Microsoft says agents do it *frequently*. | "Agents often write tests like this." |
| B6 | AI-02 | "A rule in prose is followed most of the time" has no source. | "A lint can't be forgotten. A rule in prose can." |
| B7 | DOC-05, OWN-01, DOC-06, FFI-04 | We rely on a source without citing it, or leave out its exception. | Cite `M-NO-PRELUDE`, `M-SERVICES-CLONE` and the two SCRC macro drafts. In FFI-04, say ANSSI also accepts a strong guarantee from the C side |

---

## C. Levels that break our own definition

We define **Must** as "risks undefined behaviour, a security hole, an outage or a build nobody can
reproduce". 36 of the 89 rules are Must. These four don't fit:

| # | Rule | Now | Proposed | Why |
|---|---|---|---|---|
| C1 | TOOL-03 Format with `rustfmt` | Must | Should | Untidy code isn't an outage |
| C2 | DOC-01 Naming conventions | Must | Should | Misleading, but not dangerous |
| C3 | PERF-01 Measure first | Must | Should | Costs time, not safety |
| C4 | CON-01 Poisoned locks | Must | Should | The standard library documents recovery with `clear_poison`, once you've checked or replaced the data. Google says never. Add "Where sources differ" |

---

## D. Rules to sharpen

- **D1. Follow our own error advice.** ERR-05 asks for real error types, but API-06, ERR-02 and OWN-06
  return `String` as the error. Agents copy examples, so API-06 (a public library API) should have a small
  error struct. In the other two, add a note that `String` keeps the example short.
- **D2. API-02: deserialising skips the constructor.** We say `try_from` is "the only way in". Adding
  `#[derive(Deserialize)]` opens another: in a test, `Month` accepted 99. Add
  `#[serde(try_from = "u8")]`, which rejected it. This is the most useful single addition here.
- **D3. UNS-06: say what Miri can't do.** It can't run most foreign code. Point FFI users to
  AddressSanitizer.
- **D4. NUM-05: zero isn't the only bad divisor.** `i32::MIN / -1` also panics, even in release builds.
  `checked_div` handles both.
- **D5. TEST-02: name a tool.** The rule is called "Test properties" but never mentions `proptest`.
- **D6. PERF-04 and DOC-02 have no example.** Both are easy to show. PERF-04 can also name
  `clippy::print_stdout`, which works.
- **D7. CON-02: say what to do when you can't release the lock first.** Use `tokio::sync::Mutex`, and
  only then.

---

## E. New rules

The concurrency chapter opens by naming deadlocks as your problem, then has no rule about them. The
security chapter covers command injection but not the other two classic injection problems. CISA and the
FBI have published alerts on all three, which gives us more official government sources.

| # | Rule | Level | Source | Why |
|---|---|---|---|---|
| E1 | **SEC-07 Never join a path from input without checking it** | Must | CISA/FBI alert, May 2024; std docs | `Path::new("/srv").join("/etc/passwd")` gives `/etc/passwd`. Most people don't expect that |
| E2 | **CON-07 Take locks in one fixed order** | Should | Still needs one | Two threads that lock A then B, and B then A, stop forever. No lint we use catches it |
| E3 | **SEC-08 Bind values in SQL, never format them in** | Must | CISA/FBI alert, March 2024 | `format!` makes this mistake very easy |
| E4 | **CON-08 Know what's lost when a future is dropped** | Must | Tokio `select!` docs; Oxide RFD 400 | `select!` and timeouts drop futures halfway. `read_exact` and `write_all` can lose data |
| E5 | **CON-09 Put a time limit on every wait for the outside world** | Should | Still needs one | One silent server can hold your tasks forever |
| E6 | **API-10 Check for breaking changes before you publish** | Should | The Cargo book | `cargo semver-checks` finds many of them. It can't yet see changed parameter types |
| E7 | **API-11 Don't use `Deref` to imitate inheritance** | Should | Rust API Guidelines, C-DEREF | A common habit in ported code |

SEC-03 should cite CISA's July 2024 alert on command injection as well.

If we can't find a good source for E2 and E5, I'd label them as this guide's own advice.

**Code for E1**, tested with `/etc/passwd`, `../etc`, `a/../../x` and an empty name:
```rust
fn resolve(root: &Path, name: &str) -> Option<PathBuf> {
    let name = Path::new(name);
    let plain = name.components().all(|part| matches!(part, Component::Normal(_)));
    (plain && name.components().next().is_some()).then(|| root.join(name))
}
```
The rule should add that this doesn't stop symbolic links inside `root`.

**Considered and left out:** a faster allocator, CPU-specific builds, `no_std`, atomic orderings, and
writing your own cryptography. They're either narrow, or I have no source to support them yet.

---

## F. How rules are written

Ideas from the C++ Core Guidelines and Google's Go style guide:

- **F1. Add an "Exceptions" part.** The C++ guidelines list exceptions separately. Ours are buried in the
  text: for instance, NUM-04 ends with "Plain indexing is fine when the bound has just been checked". An
  agent needs to find that quickly. About 12 rules would get one.
- **F2. Say which rule wins.** Go's guide ranks its principles. We don't, and our rules do pull against
  each other. Proposed order: **sound, correct, secure, clear, fast**. Put it on the home page and in the
  agent files.
- **F3. Link related rules.** For example ERR-07 with FFI-07, and SEC-04 with PERF-02. Nice to have.

---

## References
- [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines)
- [Google Go style guide](https://google.github.io/styleguide/go/guide)
- [Effective Rust](https://effective-rust.com/)
- [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/)
- [Google Rust style guide](https://google.github.io/styleguide/rustguide.html)
- [ANSSI Secure Rust Guidelines](https://anssi-fr.github.io/rust-guide/)
- [`std::sync::Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html) and [`PathBuf::push`](https://doc.rust-lang.org/std/path/struct.PathBuf.html#method.push)
- [Tokio `select!`](https://docs.rs/tokio/latest/tokio/macro.select.html)
- [Oxide RFD 400](https://rfd.shared.oxide.computer/rfd/400): only its introduction was read
- CISA and FBI alerts, read as search summaries, to be read in full before we cite them: [directory traversal](https://www.cisa.gov/news-events/alerts/2024/05/02/cisa-and-fbi-release-secure-design-alert-urge-manufacturers-eliminate-directory-traversal), [SQL injection](https://www.cisa.gov/news-events/alerts/2024/03/25/cisa-and-fbi-release-secure-design-alert-urge-manufacturers-eliminate-sql-injection-vulnerabilities), [command injection](https://www.cisa.gov/news-events/alerts/2024/07/10/cisa-and-fbi-release-secure-design-alert-eliminating-os-command-injection-vulnerabilities)
- [Cargo book: SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) and [cargo-semver-checks goals for 2026](https://rust-lang.github.io/goals/2026/cargo-semver-checks.html)
