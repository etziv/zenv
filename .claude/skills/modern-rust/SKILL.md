---
name: modern-rust
description: "Current Rust (stable 1.100, edition 2024) idioms: the newest, shortest way to write each pattern the project's toolchain allows, what never to write (deprecated), and the Rust Performance Book rules that keep short code fast. Load BEFORE writing or reviewing any .rs file or Cargo.toml."
---

# Modern Rust

Checked 2026-12-01 against blog.rust-lang.org release posts, the edition guide, std docs, the Rust Performance Book
and the clippy docs (sources at the end). A release newer than this file: read its release post before using its
features, never guess; tell dev to update this file.

## 0. Find the version first (every time)
- `Cargo.toml`: `edition` and `rust-version` (MSRV, your ceiling); else `rust-toolchain.toml`; else `rustc --version`. Use only rows whose "Since" is <= that version.
- New project: latest stable (1.100 on 2026-12-01), `edition = "2024"` (since 1.85).
- The project's own patterns win where they are consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `let Ok(n) = s.parse::<u64>() else { return Err(..) };` | `match` that only extracts or returns | 1.65 |
| `async fn` / `-> impl Trait` in traits (`#[trait_variant::make(X: Send)]` for public traits) | `#[async_trait]` (keep it only when you need `dyn`) | 1.75 |
| `[const { None }; 100]`, `impl Iterator<Item: Copy>` | a `const` item only to repeat a non-Copy value; `where` clause for one bound | 1.79 |
| `static RE: LazyLock<Regex> = LazyLock::new(...)`, `LazyCell` | `lazy_static!`, `once_cell` | 1.80 |
| `#[expect(lint, reason = "...")]` | `#[allow(lint)]` (expect warns when it no longer applies) | 1.81 |
| `opt.is_none_or(\|v\| ...)`, `iter::repeat_n(x, n)` | `map_or(true, ...)`, `repeat(x).take(n)` | 1.82 |
| `-> impl Trait + use<'a, T>` | the `Captures` trick / `+ '_` | 1.82 |
| `&raw const x` / `&raw mut x` | `addr_of!` / `addr_of_mut!`, references to `static mut` | 1.82 |
| `async \|\| { ... }` with `AsyncFn*` bounds | closures returning `async move` blocks | 1.85 |
| `let (a, b): (Vec<_>, Vec<_>) = it.collect()` (tuples up to 12) | two passes or `unzip` contortions | 1.85 |
| `&dyn Sub` used as `&dyn Super` (upcasting) | an `as_super()` helper method | 1.86 |
| `v.get_disjoint_mut([i, j])`, `v.pop_if(\|x\| ...)` | `split_at_mut` index juggling, check + pop | 1.86 |
| `if let Some(x) = a && x > 0 { }` (edition 2024 only) | nested `if let` | 1.88 |
| `Cell::update`, `HashMap::extract_if` | get + set, collect keys then remove | 1.88 |
| `[false; _]`, `Result::flatten` | spelling the length out, `and_then(\|r\| r)` | 1.89 |
| `slice.array_windows::<2>()` | `windows(2)` + indexing | 1.94 |
| `cfg_select! { ... }`, `if let` guards in `match` arms, `v.push_mut(x)` | `cfg-if` crate, nested `if let` in an arm, push then `last_mut().unwrap()` | 1.95 |
| `assert_matches!(v, Pat)` (import it) | `assert!(matches!(v, Pat))` | 1.96 |
| `let mut buf = NumBuffer::new(); n.format_into(&mut buf)` | `itoa` crate | 1.98 |
| `s.trim_prefix(p)`, `flag.toggle()`, `!` as a type, `mem::DropGuard` | `strip_prefix(p).unwrap_or(s)`, `flag = !flag`, `Infallible` | 1.100 |

## 2. Edition 2024 rules (code fails, warns or changes meaning otherwise)
- `unsafe extern { pub safe fn f(); }`; `#[unsafe(no_mangle)]`, `#[unsafe(export_name)]`, `#[unsafe(link_section)]`.
- Unsafe calls inside an `unsafe fn` need their own `unsafe {}` block; `env::set_var` / `remove_var` are `unsafe`.
- `-> impl Trait` captures every lifetime in scope; opt out with `use<..>`.
- Temporaries drop earlier in `if let` and tail expressions: do not rely on a guard living to the end of the block.
- `gen` is a keyword; `Future` / `IntoFuture` are in the prelude.

## 3. Short and fast (concise never wins over speed)
- Allocation: `Vec::with_capacity` / `reserve` when the size is known; `clone_from` to reuse a buffer; `clear()` and reuse workhorse collections; one `String` reused by `read_line`; `Cow` for maybe-owned data; a string literal instead of `format!` when nothing is formatted.
- Iterators: never `collect()` only to iterate again (return `impl Iterator`, use `extend`); `filter_map`, `chunks_exact`, `iter().copied()` for small `Copy` items; iterate instead of indexing to drop bounds checks (or slice once before the loop); `get_unchecked` only as a measured last resort.
- No needless `clone()` to satisfy the borrow checker: borrow, restructure, or take ownership once.
- `#[inline]` only on small functions or hot cross-crate calls, and measure; `#[cold]` on rare paths. `SmallVec` and other tricks only when a benchmark shows a gain.
- Hashing: keep the default SipHash unless profiling shows hashing is hot and inputs are trusted, then `FxHashMap` (rustc-hash) and forbid the other one with clippy `disallowed-types`.
- Release profile for speed: `codegen-units = 1`, `lto = "fat"`, `panic = "abort"` where unwinding is not needed; `target-cpu=native` only for non-portable builds; change one setting at a time and benchmark.
- Clippy: `cargo clippy` clean on the default groups (`perf` suggestions are worth taking even in cold code); `pedantic` optional; never the whole `restriction` group.

## 4. Never write
- `try!` (`?`), `Error::description()` (`Display` / `to_string()`), `Error::cause()` (`source()`).
- Only when the MSRV has the replacement (its row's "Since"): `lazy_static` / `once_cell` (1.80), `cfg-if` (1.95), `itoa` (1.98), `addr_of!` (1.82), `#[allow]` where `#[expect]` fits (1.81). Below that, keep the crate or the old form.
- `Box::leak` + `Box::from_raw` round trips (`Box::into_raw`, or `into_non_null` from 1.99).
- `unwrap()` / `expect()` on input that can fail at run time (return `Result`; `expect` only for true invariants).

## Sources (checked 2026-12-01)
blog.rust-lang.org release posts 1.65, 1.75 (async fn in traits), 1.79-1.82, 1.85, 1.86, 1.88, 1.89, 1.91, 1.93-1.96, 1.98-1.100;
releases.rs; doc.rust-lang.org/edition-guide/rust-2024; doc.rust-lang.org/std (try!, Error); nnethercote.github.io/perf-book
(build-configuration, heap-allocations, iterators, bounds-checks, inlining, hashing, linting); doc.rust-lang.org/clippy.
