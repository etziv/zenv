---
name: modern-livewire
description: "Current Laravel Livewire (v3 and v4) idioms: the newest, shortest way to write components, forms, events, nesting and lazy parts that the project's Livewire version allows, what never to write (removed v2/v3 APIs), and the rules that keep Livewire fast. Load BEFORE writing or reviewing a Livewire component (class, single-file ⚡ component or its Blade view); Filament panels also load modern-filament."
---

# Modern Livewire

Checked 2026-12-01 against livewire.laravel.com/docs/4.x (and the 3.x upgrade guide) and github.com/livewire/livewire
releases (sources at the end). A release newer than this file: read its release notes before using its features, never
guess; tell dev to update this file. PHP itself: modern-php.

## 0. Find the version first (every time)
- `composer.lock` `livewire/livewire` (Filament pulls it in: Filament 3 -> Livewire 3, Filament 5 -> Livewire 4). Use only rows whose "Since" is <= that version.
- New project: Livewire 4.4 (Laravel 10+, PHP 8.1+); single-file components are the default.
- The project's own patterns win where they are consistent; never rewrite untouched components just to modernise them.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `#[Validate('required\|min:3')] public $title;` + `$this->validate()` before saving (`rules()` only for `Rule::unique` and other objects) | a `$rules` property for simple rules; `#[Rule]` | v3 |
| a `Form` object (`public PostForm $form;`, `wire:model="form.title"`) | many loose properties + validation in the component | v3 |
| `#[Computed] public function posts()` used as `$this->posts` | a public Eloquent collection property | v3 |
| `#[Locked] public $id;` | an unprotected id the browser can change | v3 |
| `$this->dispatch('post-created', postId: $id)` (+ `->to(...)`), `#[On('post-created')]` | `emit`, `emitTo`, `emitUp`, `dispatchBrowserEvent`, `$listeners` | v3 |
| `#[Reactive]` (only when the child must follow the parent), `#[Modelable]` for `wire:model` on a child | re-dispatching events to sync child state | v3 |
| `wire:model` (deferred, sent with the next action); `.live.debounce.300ms` only where live feedback is needed | `wire:model.defer`; `.live` on every field | v3 |
| v3: `<livewire:revenue lazy />`, `lazy="on-load"`, `#[Lazy]`; v4 adds `defer`, `#[Defer]`, `#[Lazy(bundle: true)]` (`defer` on v3 silently loads eagerly) | loading slow data in `mount()` | v3 / v4 |
| `wire:show` for show/hide without a round trip | `@if` that re-renders on the server | v3 |
| single-file component (`php artisan make:livewire`, ⚡ file) and `Route::livewire('/dashboard', 'pages::dashboard')` | Volt; class + view pairs for small components | v4 |
| `@island(name: 'stats', lazy: true)` + `wire:island="stats"` to re-render one region | splitting into child components only to limit re-rendering | v4 |
| `wire:click.async` / `#[Async]`, `.renderless`, `wire:text`, `wire:intersect`, `wire:sort`, `data-loading` | server round trips for UI-only state, custom JS for loading states | v4 |
| `.live.blur` for the old server-side blur update | `.blur` / `.change` expecting a request (client-only since v4.1) | v4.1 |

## 2. Short and fast (concise never wins over speed)
- Public properties travel to the browser and back on every request: keep them small and scalar; load collections in `#[Computed]` (memoised per request; `persist: true` / `cache: true` across requests when the data allows it) so `select()` and eager loading survive.
- Keep `wire:model` deferred; debounce `.live`; use client-side `$dispatch`, `$parent`, Alpine or `wire:show` for UI-only changes.
- Always `wire:key` on loop items (still needed with smart keys).
- Slow parts lazy or deferred; islands to re-render only what changed; a plain Blade component when nothing on it is interactive.
- Eloquent rules from modern-php apply inside components: no query per row, eager load, paginate.

## 3. Never write
- v3 removed: `emit*`, `dispatchBrowserEvent`, `wire:model.defer`, `@entangle(...).defer`, `$this->page` (`getPage` / `setPage`), `wire:click.prefetch`, `$this->id` (`getId()`), `livewire:load` (`livewire:init`), binding straight to model properties.
- v4 removed: unclosed `<livewire:x>` tags, `wire:scroll` (`wire:navigate:scroll`), `wire:transition.*` modifiers, `$wire.$js('n', fn)`, `commit` / `request` hooks (`interceptMessage` / `interceptRequest`); `stream()` takes the content first and `el:` (was `to:`).
- Secrets or other users' data in public properties (the browser sees them).

## Sources (checked 2026-12-01)
livewire.laravel.com/docs/4.x/{installation,validation,computed-properties,properties,events,nesting,lazy,wire-model,islands,upgrading},
livewire.laravel.com/docs/3.x/upgrading, github.com/livewire/livewire/releases (v4.0.0, v4.4.10, v3.8.12).
