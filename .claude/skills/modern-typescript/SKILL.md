---
name: modern-typescript
description: "Current TypeScript (5.x-7.0) and JavaScript (ES2022-ES2026) idioms: the newest, shortest way to write types, config and code that the project's TS, Node and browser targets allow, what never to write (TS 7 hard errors, enums under type stripping), and the rules that keep short code fast. Load BEFORE writing or reviewing any .ts/.tsx/.js/.mjs file or tsconfig.json (React components also load modern-react)."
---

# Modern TypeScript and JavaScript

Checked 2026-12-01 against devblogs.microsoft.com/typescript, typescriptlang.org release notes and handbook, TC39
finished proposals, MDN and nodejs.org (sources at the end). A release newer than this file: read its announcement
before using its features, never guess; tell dev to update this file.

## 0. Find the versions first (every time)
- `package.json`: `typescript` (7.x = native Go compiler, no compiler API: tools needing it use `@typescript/typescript6`); `engines.node` or `.nvmrc`; `tsconfig.json` `target`/`lib`. Use only rows whose "Since" is <= those versions.
- Code that runs in the browser: a JS feature must also be Baseline for the project's browser policy; newer ones follow modern-web-guidance (fallback or feature detection).
- New project: TypeScript 7.0, Node 26 LTS, `strict` (default since 6.0).
- The project's own patterns win where they are consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that (TypeScript)
| Write | Not | Since |
|---|---|---|
| `const cfg = { port: 80 } satisfies Config` | `const cfg: Config = {...}` (loses the literal types) or `as Config` | 4.9 |
| `const Status = { Draft: 'draft', Sent: 'sent' } as const; type Status = typeof Status[keyof typeof Status]` | `enum` (fails under Node type stripping and `erasableSyntaxOnly`) | any |
| `function f<const T extends readonly string[]>(a: T)` | asking callers to write `as const` | 5.0 |
| `using conn = open();` / `await using` / `DisposableStack` | `try { } finally { conn.close() }` | 5.2 (runtime: check support) |
| `fallback?: NoInfer<C>` | an extra type parameter only to stop inference | 5.4 |
| `xs.filter(x => x !== undefined)` (predicate inferred) | a hand-written `(x): x is T =>` guard | 5.5 |
| `import type { User } from './user.ts'` + `verbatimModuleSyntax` | mixed value/type imports the compiler must elide | 5.0 |
| plain `private readonly repo: Repo` field assigned in the constructor | parameter properties `constructor(private repo: Repo)` (not erasable) | 5.8 rule |
| `unknown` + narrowing; `Record<K, V>`; discriminated unions with an exhaustive `switch` (`satisfies never`) | `any`, `{ [k: string]: any }`, boolean flag soup | any |

## 2. Write this, not that (JavaScript, also inside TS)
| Write | Not | Since |
|---|---|---|
| `arr.at(-1)` | `arr[arr.length - 1]` | ES2022 |
| `arr.findLast(fn)`, `findLastIndex` | `[...arr].reverse().find(fn)` | ES2023 |
| `toSorted()`, `toReversed()`, `toSpliced()`, `with(i, v)` | `[...arr].sort()` / copy then mutate | ES2023 |
| `Object.groupBy(items, i => i.type)`, `Map.groupBy` | `reduce` into an object | ES2024 |
| `const { promise, resolve, reject } = Promise.withResolvers()` | `let resolve; new Promise(r => resolve = r)` | ES2024 |
| `a.union(b)`, `intersection`, `difference`, `isSubsetOf` on `Set` | spread + filter | ES2025 |
| iterator helpers `map.values().filter(f).take(10).toArray()` | `Array.from(map.values()).filter(f).slice(0, 10)` | ES2025 |
| `RegExp.escape(s)`, `Promise.try(fn)` | a hand-written escape regex, `new Promise(r => r(fn()))` | ES2025 |
| `await Array.fromAsync(stream)` | `for await` push loop | ES2026 |
| `map.getOrInsertComputed(k, () => [])` | `if (!map.has(k)) map.set(k, [])` | ES2026 (newly Baseline) |
| `structuredClone(obj)` | `JSON.parse(JSON.stringify(obj))` | Baseline 2022 |
| `new Error('x', { cause: err })` | losing the original error | ES2022 |
| `Intl.*` / `Temporal` only where supported (Temporal: not Baseline, check) | date libraries for simple formatting | - |

## 3. tsconfig (6.0 defaults, carried into 7.0)
- Defaults now: `strict: true`, `module: esnext`, latest ES `target`, `types: []` (add `"types": ["node"]` where needed; listing `types` also speeds builds 20-50%), `rootDir` = the tsconfig folder, `noUncheckedSideEffectImports: true`.
- Bundler app (Vite): `"moduleResolution": "bundler"`, `"noEmit": true`. Node run directly from `.ts`: `"module": "nodenext"`, `"erasableSyntaxOnly": true`, `"verbatimModuleSyntax": true`, `"rewriteRelativeImportExtensions": true`, imports with `.ts` extensions.
- Node type stripping (stable since 24.12 / 25.2) ignores tsconfig: no `paths`, no `.tsx`, no enums, runtime namespaces, parameter properties or decorators.

## 4. Short and fast (concise never wins over speed)
- One pass over large arrays: a `for...of` or a single `reduce` beats `map().filter().map()` chains that allocate each step; iterator helpers on a `Map`/`Set`/generator are lazy (no intermediate array).
- Lookups in loops: build a `Map` / `Set` once, never `arr.includes` / `find` inside a loop over another large array (O(n*m)).
- No spread in a loop (`acc = [...acc, x]`, `{...acc, [k]: v}` in `reduce` is O(n^2)): `push` / assign on a local, or `Object.groupBy`.
- Concurrency: `Promise.all` / `Promise.allSettled` for independent awaits (sequential `await` in a loop and `Array.fromAsync` run one by one).
- `structuredClone` is a deep copy: do not clone what you can share or `transfer`.
- Compile speed: `interface extends` over big intersections, explicit return types on exported functions, unions under ~12 members or a base type, named conditional types.

## 5. Never write
- TS 7 hard errors: `target: es5`, `downlevelIteration`, `moduleResolution: node`/`node10`/`classic`, `module: amd`/`umd`/`systemjs`/`none`, `baseUrl`, `esModuleInterop: false`, `allowSyntheticDefaultImports: false`, `alwaysStrict: false`, `module Foo {}` (namespace keyword), `import ... assert {}` (`with {}`).
- `enum` and `const enum` in new code (an `as const` object instead), `namespace` with runtime code, `any` where `unknown` works, `// @ts-ignore` (`@ts-expect-error` with a reason), `var`, `arguments`, `.then` chains where `async/await` reads flatter.

## Sources (checked 2026-12-01)
devblogs.microsoft.com/typescript (announcing 6.0, 7.0, 7.1 beta); typescriptlang.org/docs/handbook/release-notes/typescript-4-9 .. 5-8,
/docs/handbook/enums; github.com/microsoft/TypeScript/wiki/Performance; github.com/tc39/proposals finished-proposals.md;
developer.mozilla.org (Baseline per feature, Iterator, Array.fromAsync, structuredClone); nodejs.org/api/typescript.html,
nodejs.org/en/about/previous-releases.
