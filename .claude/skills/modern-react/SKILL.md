---
name: modern-react
description: "Current React (19-19.3), React Compiler 1.0 and Inertia (v2/v3) idioms: the newest, shortest way to write components, forms, refs, context and data loading that the project's versions allow, what never to write (removed APIs), and the rules that keep short code fast. Load BEFORE writing or reviewing any .jsx/.tsx component (with modern-typescript for the TS itself)."
---

# Modern React

Checked 2026-12-01 against react.dev (blog, reference, compiler docs), inertiajs.com/docs and vite.dev (sources at
the end). A release newer than this file: read its blog post before using its features, never guess; tell dev to
update this file. Client apps (Vite, Laravel + Inertia), not Next.js: no Server Components, `"use client"`, Server
Actions or `cacheSignal`.

## 0. Find the versions first (every time)
- `package.json`: `react`, `@inertiajs/react`, `vite`, `@vitejs/plugin-react`, `babel-plugin-react-compiler`. Use only rows whose "Since" is <= the installed version.
- New project: React 19.3, Inertia v3 (needs React 19, PHP 8.2, Laravel 11), Vite 8 (Node 20.19+ / 22.12+), React Compiler 1.0.
- The project's own patterns win where they are consistent; never rewrite untouched components just to modernise them.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `function Input({ ref, ...p }) { return <input ref={ref} {...p} /> }` | `forwardRef` | 19 |
| `<ThemeContext value="dark">` | `<ThemeContext.Provider value=...>` | 19 |
| `use(ThemeContext)` (allowed after an early return or in a condition) | `useContext` where a condition is needed | 19 |
| `const [state, action, isPending] = useActionState(fn, null)` + `<form action={action}>` | `useState` for pending/error + `onSubmit` + `preventDefault` (plain React forms) | 19 |
| `const { pending } = useFormStatus()` (from `react-dom`) in a submit button | passing `isSubmitting` down as a prop | 19 |
| `useOptimistic(current)` | copying state for an optimistic update by hand | 19 |
| `startTransition(async () => { ... })` | manual `isPending` flags around async work | 19 |
| `<title>`, `<meta>`, `<link>` rendered in the component | `react-helmet` or an effect writing `document.title` (Inertia: its `<Head>`) | 19 |
| ref callback returning a cleanup `ref={n => { ...; return () => ... }}` | a separate effect to undo what the ref set up | 19 |
| `function Btn({ size = 'md' })` | `Btn.defaultProps` | 19 (removed) |
| `<Activity mode={open ? 'visible' : 'hidden'}>` to keep hidden UI's state | `{open && <Panel />}` + lifting state up only to keep it | 19.2 |
| `useEffectEvent(fn)` for event-like logic an effect calls (never in deps) | a dependency list with `// eslint-disable` | 19.2 |
| `<ViewTransition>` / `<Fragment ref>` | hand-written FLIP animations / wrapper `<div>` only for a ref | 19.3 (confirm it is in your installed version) |
| no `useMemo` / `useCallback` / `memo` when the React Compiler is on | manual memoisation everywhere | Compiler 1.0 |

## 2. Inertia (check `@inertiajs/react`)
- v2+: `Inertia::defer()` + `<Deferred data="x" fallback={...}>` for slow props; `<Link prefetch="hover">` (`cacheFor`); `usePoll(ms)`; `Inertia::scroll(fn () => X::paginate())` + `<InfiniteScroll data="x">` for infinite lists, `Inertia::merge()` for a hand-made "load more"; partial reloads `router.reload({ only: [...] })`; `<Form action={url} method="post">{({ errors, processing }) => ...}</Form>` for ordinary forms (`resetOnSuccess`), `useForm` only for programmatic control (check the installed v2 minor has `<Form>` / `<InfiniteScroll>`: inertiajs.com/docs/v2).
- v3: Precognition `validate` on `<Form>`; `router.optimistic(fn).post(...)`; `useHttp` instead of axios; `usePoll` `background: 'continue'` instead of `keepAlive`; `Inertia::optional` (was `lazy`); `router.cancelAll`; ESM-only packages.
- Data comes as page props from Laravel: no TanStack/SWR or fetch-in-effect for page data.

## 3. Short and fast (concise never wins over speed)
- React Compiler on (new projects): Vite 8 + `@vitejs/plugin-react` 6: `react()` plus `babel({ presets: [reactCompilerPreset()] })` from `@rolldown/plugin-babel`; `"use no memo"` opts one component out. Keep existing `useMemo`/`useCallback` (removing them can change behaviour); add new ones only to keep an effect dependency stable.
- Without the compiler: memoise only what a profile shows is slow (a heavy computation, a prop to a `memo` child).
- No effect for what render can compute: derive values during render, reset state with `key`, run user-caused logic in the event handler, never chain effects; subscriptions via `useSyncExternalStore`; a fetch in an effect needs an `ignore` cleanup.
- Keep state as low as possible and pass JSX as `children` so a parent update does not re-render the subtree.
- Stable, unique `key`s from the data (never the index for lists that reorder or filter).
- Long lists: paginate or virtualise (render only what is visible); split rarely used screens with `lazy()` + `<Suspense>`.
- `useTransition` / `useDeferredValue(v, initial)` for an expensive update that should not block typing.
- Measure in a production build (React DevTools Profiler), not in dev mode.

## 4. Never write
- Removed in 19: `propTypes` (ignored), `defaultProps` on function components, string refs, legacy context (`contextTypes`, `getChildContext`), `createFactory`, `ReactDOM.render` / `hydrate` / `unmountComponentAtNode` / `findDOMNode`, `react-dom/test-utils` (`import { act } from 'react'`), `react-test-renderer/shallow`.
- Deprecated: `element.ref`, `react-test-renderer`; renamed: `ReactDOM.useFormState` -> `useActionState` (19). On 19+ only: `forwardRef` and `Context.Provider` are on the way out (React 18 projects keep them).
- TypeScript: `useRef()` without an argument, implicit returns from ref callbacks, the global `JSX` namespace (`React.JSX`), `MutableRefObject`.
- Inertia v3: `Inertia::lazy`, `router.cancel`, `keepAlive`, axios interceptors, arrow-function persistent layouts.

## Sources (checked 2026-12-01)
react.dev/blog/2024/12/05/react-19, /2024/04/25/react-19-upgrade-guide, /2025/10/01/react-19-2, /2025/10/07/react-compiler-1,
/2026/09/09/react-19-3; react.dev/learn/react-compiler/installation, /learn/you-might-not-need-an-effect, /reference/react/{memo,useMemo};
inertiajs.com/docs/v3 (upgrade guide, forms, deferred props, prefetching, polling, infinite scroll, merging props, optimistic updates);
vite.dev/blog/announcing-vite8.
