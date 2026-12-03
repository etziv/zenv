---
name: modernize-audit
description: "Audit and fix outdated code in an existing project: the official modernisation tools in report mode first (Rector, ruff UP, go fix, cargo fix/clippy, typescript-eslint, React codemods, Filament/Livewire upgraders, modern-web-guidance legacy-scan), then the 'Not' patterns of the matching modern-<lang> skill; a report with batches, then fixes per rule with tests after every batch, never above the project's pinned versions. Use for 'audit kode usang', 'modernisasi', 'perbaiki penulisan lama', before or after an upgrade."
---

# Modernize audit

Goal: old patterns replaced by the newest form the project's PINNED versions allow, with no behaviour change. Raising a
language or framework version is a separate upgrade task the boss approves, never a side effect of this audit. Bugs are
`code-review-expert`; access rules are `rbac`.

## Method
1. **Versions and baseline**: read the pinned versions (section 0 of each `modern-<lang>` skill). Run the full test suite
   and the verify commands first: if they are red, stop and report (a modernisation on a red suite cannot be proven).
   Work on the task branch only.
2. **Detect, report mode only** (table below). A tool that is not installed in the project needs the boss's yes before
   `composer require` / `pip install` / `npx`; without it, go on with step 3.
3. **Pattern pass**: for each language present, every row of the matching `modern-<lang>` table whose "Since" is <= the
   pinned version: search the code for its "Not" form (`memory.mjs find "<regex>"` labels each hit with its function).
   Skip `vendor/`, `node_modules/`, generated code, migrations already run, and intentional fallbacks.
4. **Triage every hit**: mechanical and behaviour-preserving / behaviour-changing (needs a test first: Go `omitzero`,
   ruff unsafe fixes, `maps.Clone` nil handling, React effect changes) / false positive (drop, say why).
5. **Report** (stop here when only an audit was asked): per rule: count, example `file:line`, old -> new, risk, which
   batch; totals per language; what the tools could not cover. Ask nothing technical; the boss picks which batches.
6. **Fix in batches, one rule per batch** (not one file at a time): apply (tool fix mode or by hand), read the whole
   diff, run the formatter the project uses, run the tests after EVERY batch; a red batch is reverted or fixed before the
   next. Never mix modernisation with feature changes in one task.
7. **Prove**: rerun the detectors (the fixed rules show zero), full suite, verify commands, `device-test` for anything
   on a screen. FINAL card: rules fixed, counts before/after, what was left and why.

## Tools (report mode -> fix mode)
| Ecosystem | Report | Fix | Notes |
|---|---|---|---|
| PHP (Rector, de-facto standard) | `vendor/bin/rector process --dry-run` | `vendor/bin/rector process` with the config narrowed to one rule or set per batch (`->withRules([...])` / one `->withPhpSets()` step) | config `->withPhpSets()` reads the PHP version from composer.json; legacy code: `->withPhpLevel(n)` raised step by step; run the code-style tool after; Laravel rules come from the community package `driftingly/rector-laravel` (`->withComposerBased(laravel: true)`), not from Laravel |
| Laravel ecosystem upgrades (version change = boss task) | `php artisan filament:upgrade-directory-structure-to-v4 --dry-run` | `vendor/bin/filament-v4`, `vendor/bin/filament-v5` (needs Livewire 4); Livewire 2->3 `php artisan livewire:upgrade` | Livewire 3->4 has no command (manual guide); Laravel Shift is a paid third-party service |
| Python (ruff) | `ruff check --select UP,FURB,PERF` | `ruff check --select UP006 --fix` (one rule code per batch; `--unsafe-fixes` only with tests covering) | `target-version` / `requires-python` sets the ceiling |
| Go | `go fix -diff ./...` | `go fix ./...` (Go 1.26+) | follows each file's go.mod version; review: comments inside replaced loops can be lost, `omitzero` changes JSON |
| Rust | `cargo clippy` | `cargo clippy --fix --allow-dirty` (uncommitted task branch); edition (only as part of an approved edition upgrade): `cargo fix --edition --allow-dirty`, then set `edition`, `cargo test`, `cargo fmt` | the edition fix skips doctests and macro-generated code |
| TypeScript / JS | `npx eslint .` with typescript-eslint type-checked configs (if the project has ESLint) | `npx eslint . --fix` (fixes every fixable rule at once: read the diff rule by rule, keep one rule's changes per batch) | tsconfig options deprecated in TS 6 and removed in 7: fix by hand (modern-typescript section 5) |
| React | upgrade guide warnings on React 18.3 | `npx codemod@latest react/19/migration-recipe`; types: `npx types-react-codemod@latest preset-19 <dir>` | only as part of an approved React 19 upgrade |
| Kotlin / Android | `./gradlew lint` | AGP Upgrade Assistant only as part of an approved AGP upgrade (Android Studio GUI: ask the boss) | start from a clean state |
| HTML / CSS / browser JS | `npx -y modern-web-guidance@1.0.3 legacy-scan <path> --json` (needs the boss's npx permission) | by hand, each finding checked against its keepWhen/dropWhen | covers ~20% of the guides; report-only by design |

## Never
- Raise `require.php`, `go`, `edition`, `requires-python`, `target`, a framework major or a dependency as part of this audit.
- Apply a tool's whole fix set unread, or "unsafe" fixes without tests on the touched code.
- Rewrite code nobody asked about beyond the agreed batches; touch `vendor/`, generated or third-party code.

## Sources (checked 2026-12-01)
getrector.com/documentation (+ /set-lists); github.com/driftingly/rector-laravel; docs.astral.sh/ruff (linter, settings, rules);
go.dev/doc/go1.26, pkg.go.dev/golang.org/x/tools/go/analysis/passes/modernize; doc.rust-lang.org/edition-guide, /clippy/usage.html;
typescript-eslint.io; react.dev/blog/2024/04/25/react-19-upgrade-guide; filamentphp.com/docs/4.x/upgrade-guide, /5.x/upgrade-guide;
livewire.laravel.com/docs/4.x/upgrading; developer.android.com (AGP Upgrade Assistant, lint);
developer.chrome.com/docs/modern-web-guidance/modernization-workflow.
