# Unsafe code
slug: unsafe
lead: Every guarantee Rust gives you rests on the unsafe code being right. Write as little as you can, and prove what you write.
group: correct

## UNS-01 Forbid unsafe code unless the crate needs it
level: must
enforce: unsafe_code = "forbid"
sources: anssi:LANG-UNSAFE, google:unsafe-code, microsoft:M-UNSAFE, chromium:unsafe, fuchsia:unsafe, android:rust-2025

There are three good reasons to write `unsafe`: calling foreign code or hardware, building an abstraction that doesn't exist yet, and a performance problem you have measured. Shortening code, dodging a lifetime, or forcing a type to be `Send` are not among them. Turn the lint on by default, so that needing `unsafe` becomes a visible decision.

### Prefer
```toml
[lints.rust]
unsafe_code = "forbid"
```
> `"forbid"` Unlike "deny", no #[allow] further down can undo it

### Differs
Chromium needs no extra approval for unsafe code and leaves it to ordinary review. Fuchsia sends every unsafe change to a dedicated reviewer. Google's Android team reports that about 4% of its Rust is inside `unsafe` blocks and says a total ban isn't workable for an operating system.

## UNS-02 Put a `SAFETY:` comment on every unsafe block
level: must
enforce: clippy::undocumented_unsafe_blocks
sources: chromium:unsafe, linux:coding-guidelines, google:unsafe-code, fuchsia:unsafe
related: UNS-03, AI-03

The comment says how this code meets each requirement of the operation it calls. Writing it is often how you find out that it doesn't. Keep it complete and precise, and assume the reader knows Rust.

### Avoid
```rust
fn first(bytes: &[u8]) -> u8 {
    unsafe { *bytes.get_unchecked(0) }
}
# assert_eq!(first(b"a"), b'a');
```
> `get_unchecked(0)` Undefined behaviour if the slice is empty

### Prefer
```rust
fn first(bytes: &[u8]) -> Option<u8> {
    if bytes.is_empty() {
        return None;
    }
    // SAFETY: `bytes` is not empty, so index 0 is in bounds.
    Some(unsafe { *bytes.get_unchecked(0) })
}
# assert_eq!(first(b"a"), Some(b'a'));
# assert_eq!(first(b""), None);
```
> `bytes.is_empty()` This check is what the comment below relies on
> `SAFETY:` States the fact a reviewer has to confirm

### Note
This example shows the comment, not a reason to use `unsafe`. Here `bytes.first().copied()` is the right code.

## UNS-03 Document the contract of every `unsafe fn`
level: must
enforce: clippy::missing_safety_doc, unsafe_op_in_unsafe_fn
sources: api:C-FAILURE, microsoft:M-CANONICAL-DOCS, linux:coding-guidelines, anssi:LANG-UNSAFE-ENCP

`unsafe` on a function hands a duty to the caller. The `# Safety` section lists that duty in full. If a condition isn't written there, the caller can't be expected to meet it, and you can't rely on it.

### Prefer
```rust
/// Reads the `u32` at `ptr`.
///
/// # Safety
///
/// `ptr` must be non-null, aligned for `u32`, and point to an initialised
/// `u32` that no other thread writes to during the call.
pub unsafe fn read_reg(ptr: *const u32) -> u32 {
    // SAFETY: the caller upholds the requirements listed above.
    unsafe { ptr.read_volatile() }
}
# let x = 7u32;
# // SAFETY: `&x` is a valid, aligned, initialised u32.
# assert_eq!(unsafe { read_reg(&x) }, 7);
```
> `# Safety` What the caller has to guarantee
> `unsafe { ptr.read_volatile() }` Still needs a block of its own inside an unsafe fn

## UNS-04 Wrap unsafe code in a safe API that can't be misused
level: must
sources: anssi:LANG-UNSAFE-ENCP, microsoft:M-UNSOUND, google:unsafe-code, fuchsia:unsafe
related: FFI-01, API-02

If any sequence of safe calls can reach undefined behaviour, the API is unsound, however unlikely the sequence. Keep the fields that uphold the invariant private, and remember that every function in the module can break it. When you can't make the API safe, mark it `unsafe` and document why.

### Avoid
```rust
/// Callers can set `len` past the end of `data`, then call `last`.
pub struct Stack {
    pub data: [u8; 16],
    pub len: usize,
}

impl Stack {
    pub fn last(&self) -> u8 {
        unsafe { *self.data.get_unchecked(self.len - 1) }
    }
}
```
> `pub len: usize,` Anyone can set this to 200 from safe code
> `get_unchecked(self.len - 1)` Then this reads memory that isn't ours

### Prefer
```rust
pub struct Stack {
    data: [u8; 16],
    len: usize, // Invariant: len <= data.len()
}

impl Stack {
    pub fn push(&mut self, byte: u8) -> Result<(), u8> {
        let slot = self.data.get_mut(self.len).ok_or(byte)?;
        *slot = byte;
        self.len += 1;
        Ok(())
    }

    pub fn last(&self) -> Option<u8> {
        self.data[..self.len].last().copied()
    }
}
# let mut s = Stack { data: [0; 16], len: 0 };
# assert_eq!(s.last(), None);
# s.push(3).unwrap();
# assert_eq!(s.last(), Some(3));
```
> `len: usize, // Invariant: len <= data.len()` Private, so only this module can break it
> `.last().copied()` Safe code turned out to be enough

## UNS-05 Keep unsafe blocks small
level: should
enforce: clippy::multiple_unsafe_ops_per_block
sources: chromium:unsafe, anssi:LANG-UNSAFE

Put only the operation that needs it inside the block. A long block hides which line carries the risk, and it lets new unsafe operations slip in unnoticed.

### Avoid
```rust
# let v = b"abc";
// SAFETY: `v` is not empty, so index 0 is in bounds.
let (first, text) = unsafe { (*v.get_unchecked(0), std::str::from_utf8_unchecked(v)) };
# assert_eq!((first, text), (b'a', "abc"));
```
> `from_utf8_unchecked(v)` Also needs valid UTF-8, which the comment doesn't mention

### Prefer
```rust
# fn main() -> Result<(), std::str::Utf8Error> {
# let v = b"abc";
// SAFETY: `v` is not empty, so index 0 is in bounds.
let first = unsafe { *v.get_unchecked(0) };
let text = std::str::from_utf8(v)?;
# assert_eq!((first, text), (b'a', "abc"));
# Ok(())
# }
```
> `unsafe { *v.get_unchecked(0) }` One operation, and the comment covers all of it
> `from_utf8(v)?` On its own it had no proof, so now it's checked

## UNS-06 Run Miri on all unsafe code
level: must
enforce: cargo +nightly miri test
sources: microsoft:M-UNSAFE, aws:kani, anssi:UNSAFE-NOUB

Undefined behaviour can pass every ordinary test and break with the next compiler. Miri runs your tests in an interpreter that detects many kinds of it. It only sees the paths your tests take, so test the edges too, including closures that panic and badly behaved trait implementations. For critical code, AWS uses the Kani model checker to prove properties across all inputs within a bound.

### Prefer
```bash
rustup +nightly component add miri
cargo +nightly miri test
```
> `miri test` Runs your tests in an interpreter that reports undefined behaviour

### Note
Miri needs a nightly toolchain. Use it for checking only, and keep building releases with stable. It can't run most foreign code, so test calls into C with AddressSanitizer as well.

## UNS-07 Don't implement `Send` or `Sync` by hand
level: should
optional: clippy::non_send_fields_in_send_ty
sources: anssi:LANG-SYNC-TRAITS, microsoft:M-UNSAFE
related: CON-04

The compiler works these out from a type's fields. A manual implementation turns the data-race check off for that type and for everything that contains it.

### Avoid
```rust
use std::rc::Rc;

struct Shared(Rc<u32>);
// Wrong: cloning an `Rc` from two threads is a data race.
unsafe impl Send for Shared {}
```
> `unsafe impl Send` Turns off the check that would have caught this

### Prefer
```rust
use std::sync::Arc;

struct Shared(Arc<u32>);
# fn assert_send<T: Send>() {}
# assert_send::<Shared>();
```
> `Arc<u32>` Already Send, so there's nothing to promise

### Except
A real synchronisation primitive, or a wrapper around a foreign handle, may need one. Justify it in writing, as UNS-02 asks.

## UNS-08 Never create uninitialised values
level: must
enforce: clippy::uninit_assumed_init, clippy::uninit_vec
sources: anssi:MEM-UNINIT

`mem::uninitialized` is deprecated and can't be used correctly for most types. `MaybeUninit` is the sound replacement, and each use needs its own justification. Most code needs neither, because an initialised buffer is usually fast enough.

### Avoid
```rust,no_run
let mut buf: Vec<u8> = Vec::with_capacity(1024);
unsafe { buf.set_len(1024) };
```
> `buf.set_len(1024)` These 1,024 bytes were never written

### Prefer
```rust
let mut buf = vec![0u8; 1024];
# buf[0] = 1;
# assert_eq!(buf.len(), 1024);
```
> `vec![0u8; 1024]` Every byte has a value, and no unsafe is needed

## UNS-09 Use `unsafe` only to mean undefined behaviour
level: should
sources: microsoft:M-UNSAFE-IMPLIES-UB

Deleting a database is dangerous, but it's not undefined behaviour. If `unsafe` also means "be careful", reviewers stop reading it as a memory-safety warning. Use a clear name or a confirmation type for operations that are merely destructive.

### Avoid
```rust
# struct Db;
impl Db {
    pub unsafe fn drop_all_tables(&self) {}
}
```
> `unsafe fn` Dangerous for the business, but no memory is at risk

### Prefer
```rust
# struct Db;
/// Proof that the caller confirmed the deletion.
pub struct Confirmed(());

impl Db {
    pub fn drop_all_tables(&self, _confirmed: Confirmed) {}
}
```
> `_confirmed: Confirmed` The caller can't get here without confirming
