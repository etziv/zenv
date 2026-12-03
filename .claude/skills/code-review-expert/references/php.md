# PHP, Laravel, Livewire, Filament: bug classes

## Analysers (use what the project has; new installs need the boss's yes)
- `php -l <file>`; PHPStan `vendor/bin/phpstan analyse` at the project's level (8 adds nullable access, 10 implicit mixed);
  Larastan (community, `larastan/larastan`) for Laravel-aware types. `php artisan test --compact`.
- Dev-only guards that surface bugs: `Model::preventLazyLoading(! app()->isProduction())`, `preventSilentlyDiscardingAttributes`.

## Language
- Loose comparison: `"1" == "01"`, `"10" == "1e1"`, `100 == "1e2"` are true; `in_array`/`array_search` without `strict: true`; `switch` compares loosely. Use `===`, `match`, strict flags.
- Floats for money or exact sums ("never trust floating-point results to the last digit"): integers in the smallest unit or bcmath / `brick/money` if the project has it; never `==` on floats.
- `declare(strict_types=1)` is per file and only for calls made from that file; values from requests are strings: cast/validate before arithmetic or comparison.
- Null: `->first()` / `find()` / optional relations return null; `$a['key']` on a missing key; `?->` hides a null that should be an error.
- `empty("0")` is true, `isset($x)` false for null: wrong for form values like 0 or "0".
- Array functions keep keys: `array_filter` leaves gaps (then `json_encode` gives an object); `array_merge` renumbers int keys, `+` keeps the left.
- Dates: `Carbon` mutability (`$d->addDay()` changes `$d`; use `CarbonImmutable` or `->copy()`), app timezone vs DB timezone, `endOfDay` on ranges.

## Laravel
- Raw SQL with input: `DB::raw`, `whereRaw`, `orderByRaw`, `selectRaw` built from request data; column or `orderBy` names from input (allow-list them). MySQL compares a string column with a number by casting: `where('token', 0)` matches `'abc'`.
- Mass assignment: `$guarded = []` or `fill($request->all())`; validated data only (`$request->validated()`).
- Validation gaps: rules missing on a field that is saved, `exists`/`unique` without the tenant scope, `sometimes` vs `required` confusion, arrays validated without `*.` rules.
- Authorization gaps: an action without `authorize` / policy / `can:` middleware; a policy method missing (then the gate denies or `Gate::before` allows silently); see `rbac`.
- Transactions: multi-step writes without `DB::transaction`; events/jobs dispatched inside a transaction that rolls back (`afterCommit`); `lockForUpdate` missing on check-then-update.
- Queues: jobs not idempotent (retry = double effect); models serialised then deleted (`ModelNotFoundException`); `ShouldBeUnique` missing on jobs that must not overlap; long jobs past `retry_after`.
- N+1 and memory: relations in loops/Blade/API resources without `with()`; `->get()` / `all()` on big tables; updating while chunking without `chunkById`.
- Cache: keys without the user/tenant; stale cache after writes; `remember` closures returning null.
- Files: user-controlled paths in `Storage`, missing MIME/size validation, public disk for private files.

## Livewire
- Public properties are client-editable: ids and prices without `#[Locked]`, model ids trusted on submit; re-check authorization in every action method.
- `wire:key` missing in loops (state jumps between rows); validation only on `updated` but not on save.
- Heavy public collections re-hydrated each request; computed properties used instead.

## Filament
- Resource pages without policy methods or `canAccess()`; `getEloquentQuery()` without the owner/tenant scope (other users' rows in tables, exports, global search).
- Actions without `->authorize()` / visibility that is only UI; bulk actions over unscoped records.
- Form `->dehydrated(false)` / `->disabled()` fields still saved, or hidden fields not saved; `->relationship()` selects without scoping options.
- Table columns that query per row (`state(fn ...)` with a query) instead of `counts()` / eager loads.
