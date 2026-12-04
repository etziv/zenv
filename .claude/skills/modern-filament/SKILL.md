---
name: modern-filament
description: "Current Filament (v3, v4, v5) idioms for Laravel admin panels: the right API for the project's major (schemas, unified actions, resource layout), what changed 3 -> 4 -> 5, what never to write, and the rules that keep panels and tables fast. Load BEFORE writing or reviewing a Filament resource, page, form, table, widget or panel provider (custom Blade views: filament-custom-ui)."
---

# Modern Filament

Checked 2026-12-01 against filamentphp.com/docs (3.x, 4.x, 5.x, upgrade guides) and github.com/filamentphp/filament
releases (sources at the end). A release newer than this file: read its release notes before using its features, never
guess; tell dev to update this file. Livewire: modern-livewire; PHP and Eloquent: modern-php.

## 0. Find the major first (every time)
- `composer.lock` `filament/filament`. The API differs per major: write only what the installed major has.
  - v3 (`^3.2`): PHP 8.1+, Laravel 10+, Livewire 3, Tailwind 3 theme via `tailwind.config.js`.
  - v4: PHP 8.2+, Laravel 11.28+, Tailwind 4.1+ (custom theme only).
  - v5 (`~5.10`, current 5.12): PHP 8.2+, Laravel 11.28+, Livewire 4, Tailwind 4.1+. Same code shape as v4.
- New panel: Filament 5. Never upgrade a major as a side effect; an upgrade is its own task with the official script.

## 1. v4 / v5 (also what changed from v3)
| Write (v4+) | Not (v3 style) |
|---|---|
| `public static function form(Schema $schema): Schema { return $schema->components([...]); }` | `form(Form $form): Form` + `->schema([...])` |
| `Filament\Schemas\Components\{Section, Grid, Fieldset, Tabs}`; `Filament\Schemas\Components\Utilities\{Get, Set}` | `Filament\Forms\Components\Section`, `Filament\Forms\Get` |
| `Filament\Actions\EditAction`, `DeleteAction`, `BulkActionGroup` (one namespace) | `Filament\Tables\Actions\EditAction` |
| `$table->recordActions([...])->toolbarActions([...])` | `->actions([...])->bulkActions([...])` |
| `Resources/Customers/{CustomerResource.php, Pages/, Schemas/CustomerForm.php, Tables/CustomersTable.php}` | everything inside one resource class (v3 layout) |
| custom theme CSS with `@source` | `tailwind.config.js` |
| `->columnSpanFull()` where a Section/Grid must be full width | relying on full width (no longer the default) |
| filters deferred (default; `deferFilters(false)` only when instant filtering is required) | instant filters on large tables |

- v4 defaults to know: `unique()` ignores the current record, enum fields return enum instances, file visibility is private, the `'all'` pagination option is gone, sorting by primary key is on.
- v3 projects: keep v3 APIs (`Form`, `->schema()`, `Tables\Actions`, `->actions()`); do not mix v4 names in.

## 2. Short and fast (concise never wins over speed)
- Forms: client-side reactivity first: `visibleJs()`, `hiddenJs()`, `afterStateUpdatedJs()` (v4+) instead of `live()`; when the server must react: `live(onBlur: true)` or `live(debounce: 500)`, and limit re-rendering with `partiallyRenderComponentsAfterStateUpdated([...])` / `skipRenderAfterStateUpdated()` (v4+).
- Tables: relationship columns with dot notation (`author.name`) are eager-loaded; use `counts('orders')`, `exists()`, `avg()` instead of a column that queries per row (they add the `withCount` themselves: do not repeat it in `getEloquentQuery()`); `paginationMode(PaginationMode::Simple)` or `Cursor` on big tables (no total count), `deferLoading()` / `lazyLoaded()` for slow tables, `searchOnBlur()`, `splitSearchTerms(false)` on large data; index the columns you search and sort.
- Scope a resource's data once in `getEloquentQuery()` (tenancy, soft deletes, eager loads), not in every column.
- Production: `php artisan filament:optimize` (and Laravel's `optimize`) in the deploy, never on a dev machine.

## 3. Never write
- v4/v5: `Form $form`, `->schema()` on the top-level form, `Filament\Tables\Actions\*`, `->actions()` / `->bulkActions()`, `tailwind.config.js` themes, table override methods removed in v4.
- Any version: authorization only by hiding a button (use policies: Filament checks `viewAny`, `create`, `update`, `delete`); raw HTML from users in `->html()` / `HtmlString`; a query inside `->state(fn ...)` / `->formatStateUsing()` for every row.

## Sources (checked 2026-12-01)
filamentphp.com/docs/3.x/panels/installation, /4.x/upgrade-guide, /4.x/forms/overview, /4.x/tables/overview, /5.x/upgrade-guide,
/5.x/introduction/installation; github.com/filamentphp/filament/releases (v5.12.3, v4.17.3, v3.3.59).
