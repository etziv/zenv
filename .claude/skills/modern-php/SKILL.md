---
name: modern-php
description: "Current PHP (8.0-8.6) and Laravel 13 idioms: the newest, shortest way to write each pattern that the project's PHP version allows, what never to write (deprecated), and the rules that keep short code fast. Load BEFORE writing or reviewing any .php file (Laravel or plain PHP)."
---

# Modern PHP

Checked 2026-12-01 against php.net release pages and migration guides, and laravel.com/docs (sources at the end).
A PHP or Laravel release newer than this file: read its release page before using its features, never guess; tell dev
to update this file.

## 0. Find the version first (every time)
- PHP: `composer.json` `require.php` (the lowest version it allows is your ceiling), else `php -v`. Laravel: `composer.lock` `laravel/framework`.
- Use only rows whose "Since" is <= that version. An older project gets no newer syntax, even when it would be shorter.
- New project: the newest PHP the chosen Laravel major supports (Laravel 13: PHP 8.3-8.5, not 8.6 yet).
- The project's own style wins where it is consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `__construct(private readonly Repo $repo) {}` | property + assignment in the body | 8.0 / 8.1 |
| `match ($v) { 1, 2 => 'a', default => 'b' }` (strict) | `switch` that only returns a value | 8.0 |
| `$user?->address?->country` | nested null checks | 8.0 |
| `str_contains`, `str_starts_with`, `str_ends_with` | `strpos(...) !== false` | 8.0 |
| named args `htmlspecialchars($s, double_encode: false)` | positional defaults filled in to reach one argument | 8.0 |
| `enum Status: string { case Draft = 'draft'; }` | class constants used as an enum | 8.1 |
| `public readonly int $id` | private property + getter | 8.1 |
| `$this->handle(...)`, `strlen(...)` | `[$this, 'handle']`, `'strlen'` | 8.1 |
| `Logger $log = new NullLogger()` in parameters | `$log ??= new NullLogger()` in the body | 8.1 |
| `[...$a, ...$b]` (string keys too) | `array_merge($a, $b)` for two literal arrays | 8.1 |
| `readonly class Money` | readonly on every property | 8.2 |
| `const string NAME = 'x';` | untyped class constant | 8.3 |
| `#[\Override]` on overriding methods | nothing (a renamed parent method fails silently) | 8.3 |
| `json_validate($s)` | `json_decode` only to check validity | 8.3 |
| property hooks `public string $name { set => trim($value); }` | getter/setter pair | 8.4 |
| `public private(set) string $state` | private property + public getter | 8.4 |
| `new Foo()->run()` | `(new Foo())->run()` | 8.4 |
| `array_find`, `array_find_key`, `array_any`, `array_all` | `foreach` + `break` to find or test | 8.4 |
| `?T $a = null` | `T $a = null` (implicit nullable, deprecated 8.4) | 7.1 |
| `$s \|> trim(...) \|> strtolower(...)` | nested calls read inside-out | 8.5 |
| `clone($this, ['amount' => $a])` | clone + property writes in a wither | 8.5 |
| `array_first($a)`, `array_last($a)` (plain PHP only, see Laravel) | `reset()` / `end()` / `$a[array_key_last($a)]` | 8.5 |
| `#[\NoDiscard]` on results that must be used | a comment saying so | 8.5 |
| `clamp($x, 0, 100)` | `max(0, min($x, 100))` | 8.6 |
| partial application `version_compare(?, '8.6', '>=')` | `fn ($v) => version_compare($v, '8.6', '>=')` | 8.6 |

## 2. Laravel (check `composer.lock`)
- 11+: middleware, CSRF exceptions and exception handling in `bootstrap/app.php`; model casts in `protected function casts(): array`; accessors as `Attribute::make(get: ..., set: ...)`.
- 13: attributes instead of properties or middleware arrays: `#[Middleware('auth')]`, `#[Authorize(...)]` on controllers; `#[Tries]`, `#[Backoff]`, `#[Timeout]`, `#[FailOnTimeout]` on jobs; `#[Table(...)]` on models. `Queue::route(Job::class, connection: ..., queue: ...)`, `Cache::touch()`.
- 13: `PreventRequestForgery` replaces `VerifyCsrfToken`; use `Arr::first($arr, fn ...)`, not global `array_first()` (it clashes with the polyfill).
- Prefer a framework helper that already exists (`Str`, `Arr`, collections, validation rules) over new code; stack-laravel has the depth.

## 3. Short and fast (concise never wins over speed)
- Database first: no query in a loop (eager load with `with()`), select only the columns you need, `exists()` not `count() > 0`, aggregate in SQL not in a collection, `chunkById()` / `lazyById()` for large tables. One N+1 costs more than any syntax.
- Collections over huge data: one pass (`reduce`, a `foreach`) beats a chain of `map()->filter()->map()` that copies the array each step; `LazyCollection` / `cursor()` for streams.
- `isset($map[$k])` / `array_key_exists` on a keyed array, not `in_array` on a list in a loop (O(1) vs O(n)); build the lookup map once.
- Build strings with `implode()` or one interpolation, not `.=` in a nested loop over large data.
- 8.5+: `=== []`, `match (true)` and the array callback functions are optimised; 8.6: `array_map` with a first-class or partial callable compiles to a loop. On older versions a plain `foreach` is the safe fast choice in hot paths.
- `json_validate()` before decoding large untrusted JSON you may reject.
- Measure before micro-optimising (query count, `microtime`, a profiler); production needs OPcache on (built in from 8.5). JIT is off by default and brings little to typical web apps: do not enable it as a fix.

## 4. Never write
- Any version: dynamic properties (8.2), `${var}` interpolation (8.2), `null` to a non-nullable internal parameter (8.1), `T $a = null` (8.4), `E_STRICT`, `trigger_error(..., E_USER_ERROR)`, `lcg_value()` (8.4).
- 8.5 deprecations: `(integer)`, `(boolean)`, `(double)`, `(binary)` casts; backticks for shell; `case x;` with a semicolon; `null` as an array key; `++` on a non-numeric string (`str_increment`); `__sleep` / `__wakeup` (soft-deprecated, no notice: write `__serialize` / `__unserialize`); `curl_close`, `imagedestroy`, `finfo_close`; `setAccessible()`.
- 8.6 deprecations: `return` in `finally`; a value returned from `__construct`; `is_integer`, `is_long`, `is_double`, `doubleval`; `spl_object_hash` (`spl_object_id`); `mb_ereg*` / `mb_split` (PCRE with `u`); `define()` with a third argument.
- Omitting `$escape` in `fputcsv` / `fgetcsv` / `str_getcsv` (deprecated 8.4).

## Sources (checked 2026-12-01)
php.net/releases/8.0-8.6, php.net/manual/en/migration84.*, migration85.*, migration86.new-features.php,
php.net/supported-versions.php, php.net/manual/en/opcache.configuration.php, laravel.com/docs/{releases,upgrade,eloquent-mutators,middleware}.
