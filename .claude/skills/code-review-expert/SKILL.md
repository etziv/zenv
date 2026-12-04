---
name: code-review-expert
description: "Senior-engineer bug hunt in a diff or a file set, per language (PHP/Laravel/Livewire/Filament, TypeScript/JavaScript, React, Go, Rust, Python, Kotlin/Android): run the official analysers first, walk the language's bug classes, prove each candidate with a concrete failing case (ideally a test), disprove the rest, report only real bugs. Use for 'validasi code', 'cari bug', 'review kode', before shipping a risky change, and in qa reviews; not for style or modernisation (modernize-audit) or security depth (security-audit)."
---

# Code review, expert level

Goal: find the bugs a senior engineer in that language would find, with zero noise. A finding is a concrete case: "this
input / state / timing gives this wrong result". No case, no finding; style and taste are never findings; zero findings is
a valid result. The kit's report format and severities are qa's (Must / Should / Nice, numbered).

## Method
1. **Scope**: the diff (`git diff --stat <range>`, then file by file) or the files asked for, plus what they touch: every
   caller of a changed function (`memory.mjs uses "<fn>" --depth 2`), the contract it implements, the data it writes.
2. **Versions**: read the project's language and framework versions (the matching `modern-<lang>` skill, section 0); a
   "bug" that the pinned version does not have is not a bug.
3. **Analysers first** (cheap, certain): run the commands in the language reference that the project already has
   configured or that need no install (`go vet`, `-race`, `tsc --noEmit`, `cargo clippy`, `php -l`, the project's
   PHPStan / ESLint / ruff / mypy / Android Lint config). Installing a new analyser needs the boss's yes. Every analyser
   hit is still checked by hand: report the real ones, drop false positives.
4. **Read for bug classes**: the cross-language list below, then `references/<lang>.md` for the files' language (one
   reference at a time). Read the code paths, not only the changed lines: error paths, empty and boundary inputs,
   concurrent calls, retries, the second run of a job.
5. **Prove or disprove each candidate**: reproduce it (a failing unit test is the best evidence, a command run or a
   traced input next); try to disprove it first (is it guarded by a caller, a validation rule, a DB constraint, a type?).
   Disproved -> drop it. Not reproducible but plausible -> report it as PLAUSIBLE with the exact condition.
6. **Report**: per finding: what, where (`file:line`), the concrete case, why it happens, the smallest fix, the test that
   would catch it. Severity as in qa.md: Must (bug, wrong result, data loss, crash, security, breaks at the
   expected load) > Should (risky untested path, real slowness) > Nice (only when the input cannot occur today). End with what you did not check.
When asked to fix: fix the root cause once in the shared code, the failing test first (`debugging` skill), then the
full suite.

## Cross-language bug classes (check every review)
- **Boundaries**: empty, one, max, off-by-one in ranges/pagination/slicing, last page, zero and negative amounts, very long strings, Unicode/multibyte (string length vs bytes).
- **Null / missing**: optional relation absent, key missing in an array/map/JSON, a record deleted between read and write.
- **Errors**: swallowed exceptions or ignored error returns, catch-all that hides the cause, partial writes without a transaction, retries that are not idempotent (double charge, double insert), a failed external call treated as success.
- **Concurrency and order**: check-then-act races (two requests both pass "is available"), lost updates without locking or a unique constraint, shared mutable state, async work not awaited, jobs that run twice.
- **Money and numbers**: floats for money (use integers in the smallest unit or decimals), rounding at the wrong step, integer overflow, division by zero, percentages on rounded parts.
- **Time**: time zones (store UTC, show local), DST, "today" on the server vs the user, inclusive/exclusive date ranges, timestamps compared as strings.
- **Data access**: N+1 queries, missing index on a filtered/joined column, unbounded queries/exports, missing `WHERE` scope (another tenant's/user's rows), mass assignment.
- **Input and output**: missing server-side validation, injection (SQL, shell, HTML, path), unsafe deserialisation, output not encoded for its context; depth in `security-audit`.
- **Resources**: files, connections, response bodies, timers, listeners, subscriptions not closed; caches without bounds or invalidation.
- **Contracts**: a changed function's callers broken, API shape changed without updating clients, a migration that breaks running code, a default value that changes behaviour.
- **Authorization**: an entry point without a check, a client deciding by role: `rbac` skill.

## References (read the one for the files' language)
| Language | Reference |
|---|---|
| PHP, Laravel, Livewire, Filament | `references/php.md` |
| TypeScript, JavaScript, React | `references/typescript.md` |
| Go | `references/go.md` |
| Rust | `references/rust.md` |
| Python | `references/python.md` |
| Kotlin, Android, Compose | `references/kotlin.md` |

## Sources (checked 2026-12-01)
pkg.go.dev/cmd/vet, go.dev/doc/articles/race_detector, go.dev/wiki/{CommonMistakes,CodeReviewComments}, staticcheck.dev/docs/checks;
doc.rust-lang.org/{clippy/lints.html,nomicon/what-unsafe-does.html}, github.com/rust-lang/miri, rustsec.org; docs.python.org/3/faq/programming.html,
docs.python.org/3/library/{asyncio-task,datetime}.html, docs.astral.sh/ruff/rules, mypy.readthedocs.io; php.net/manual (comparison operators,
floats, type declarations), phpstan.org/user-guide/rule-levels, github.com/larastan/larastan, laravel.com/docs (queries, eloquent);
typescriptlang.org/tsconfig, typescript-eslint.io (configs, no-floating-promises, no-misused-promises), developer.mozilla.org (equality, Date);
react.dev/reference/{rules,eslint-plugin-react-hooks,react/StrictMode}, react.dev/learn/rendering-lists; developer.android.com/kotlin/coroutines/coroutines-best-practices,
kotlinlang.org/docs/java-interop.html, developer.android.com/studio/write/lint, detekt.dev; OWASP SQL Injection Prevention Cheat Sheet.
