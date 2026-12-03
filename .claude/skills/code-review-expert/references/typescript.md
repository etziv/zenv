# TypeScript, JavaScript, React: bug classes

## Analysers (use what the project has; new installs need the boss's yes)
- `npx tsc --noEmit` (strict is the default from TS 6). Flags that catch real bugs, worth proposing: `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noImplicitReturns`, `noFallthroughCasesInSwitch`, `noImplicitOverride`.
- typescript-eslint `recommendedTypeChecked` (`parserOptions.projectService: true`): `no-floating-promises`, `no-misused-promises`. React: `eslint-plugin-react-hooks` recommended (rules-of-hooks, exhaustive-deps, purity, refs, immutability, set-state-in-effect, set-state-in-render).
- Tests: the project's Vitest/Jest + Testing Library; StrictMode in dev surfaces impure renders and missing cleanups.

## JavaScript / TypeScript
- Promises: not awaited (errors lost, order wrong), `async` callbacks in `forEach` / `array.filter` / event handlers expecting a boolean, `await` in a loop where order does not matter (slow) or `Promise.all` where one failure must not cancel the rest (`allSettled`).
- Equality and truthiness: `==`; `if (count)` dropping 0; `||` instead of `??` for defaults (0, "" lost); `NaN !== NaN` (`Number.isNaN`).
- Numbers: floats for money (`0.1 + 0.2`): integers in cents or a decimal library; `parseInt` without radix; `Number("")` is 0; unsafe integers past 2^53 from APIs (ids as strings).
- Dates: `Date` months start at 0; a date-only string parses as UTC, a date-time string as local; DST gaps; two-digit years; compare `getTime()`, not objects. Prefer Temporal where available.
- Types that lie: `as` casts and `!` hiding null; `any` from `JSON.parse` / fetch trusted without validation at the boundary; index access assumed defined.
- Mutation: shared objects/arrays mutated (sort, splice, reverse in place) where a copy was expected; default parameter objects shared.
- Resources: event listeners, intervals, subscriptions, AbortControllers never cleaned up; fetch without timeout/abort.
- Security in the browser: `innerHTML` / `dangerouslySetInnerHTML` with user data; URLs from input in `href` (`javascript:`); secrets in `VITE_*` / `NEXT_PUBLIC_*` env vars.

## React
- Rules of React: render must be pure (no side effects, no mutation of props/state/values passed to JSX), hooks at the top level only, never call a component as a function.
- Effects: missing or wrong dependencies (stale values), missing cleanup (double subscription under StrictMode), effects chained to sync state that should be derived during render, fetch in an effect without an `ignore`/abort guard (race: the older response wins).
- State: setting state from props without a `key` reset, state updates based on stale state (use the updater `setX(x => ...)`), objects mutated then set (no re-render).
- Keys: index keys on lists that reorder/filter/insert (state on the wrong row), `Math.random()` keys (remount every render), keys not unique among siblings.
- Forms: uncontrolled/controlled switch (`value` undefined then defined), double submit without a pending guard, Inertia `useForm` errors not shown for nested fields.
- Context: a new object value each render re-renders every consumer.
