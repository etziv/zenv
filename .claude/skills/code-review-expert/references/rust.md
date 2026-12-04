# Rust: bug classes

## Analysers
- `cargo clippy --all-targets` (correctness is deny-by-default: "outright wrong"; `suspicious` hits need a reason if allowed); `cargo test`.
- Unsafe code: Miri `cargo miri test` (nightly; install needs the boss's yes) finds out-of-bounds, use-after-free, uninitialised reads, misalignment, data races, aliasing (Stacked/Tree Borrows) violations; `MIRIFLAGS="-Zmiri-many-seeds"` for more interleavings.
- `cargo audit` (RustSec) or cargo-deny for vulnerable dependencies (install needs the boss's yes).

## Bug classes (safe Rust still has these)
- Panics in production paths: `unwrap()` / `expect()` / indexing `v[i]` / slicing `&s[a..b]` on input that can be missing or short; string slicing on non-char boundaries (UTF-8); `RefCell` double borrow at run time.
- Integer overflow: wraps silently in release builds (panics in debug): use `checked_*` / `saturating_*` / `strict_*` (1.91+) for money, sizes and counters from input; `as` casts that truncate or change sign.
- Errors: `let _ = fallible()` and `.ok()` discarding errors; `?` converting to a too-generic error that loses the cause; `Result` ignored from `must_use` APIs.
- Concurrency: deadlocks (two locks taken in different orders, a `MutexGuard` held across `.await`), lock poisoning ignored, `std::sync::Mutex` in async code blocking the executor, `block_on` inside an async runtime.
- Async: futures not awaited (nothing runs), cancellation safety (a `select!` branch dropping a half-done read/write), spawned tasks never joined, blocking I/O or CPU work on the async runtime without `spawn_blocking`.
- Edition 2024 temporaries: a guard or borrow in an `if let` scrutinee or tail expression now drops earlier; code that relied on it living longer.
- Unsafe: dangling or unaligned pointers, breaking aliasing (`&mut` while another reference lives), invalid values (bool, enum, char, null fn pointer), reading uninitialised memory, `Send`/`Sync` implemented on types that are not; every `unsafe` block needs a `// SAFETY:` justification you can verify.
- Floats: `==` on floats, `NaN` in sorting (`partial_cmp().unwrap()` panics: use `total_cmp`), floats for money.
- Leaks and growth: `Rc` cycles, unbounded channels or caches, `Box::leak` in a loop.
- FFI / parsing untrusted input: lengths trusted from the input, recursion depth unbounded (stack overflow).
