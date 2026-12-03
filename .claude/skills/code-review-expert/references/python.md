# Python: bug classes

## Analysers (use what the project has; new installs need the boss's yes)
- ruff bug rules: `ruff check --select B,S110,BLE001,S608,ASYNC,RUF006` (B006 mutable default, B008 call in default, B012 jump in finally, B015/B018 useless comparison/expression, B020 loop variable overrides iterator, B023 closure uses loop variable, S110 try-except-pass, BLE001 blind except, S608 SQL built from strings, ASYNC blocking calls in async code, RUF006 dangling asyncio task).
- Types: `mypy --strict` (+ `--warn-unreachable`, not included in strict) or the project's pyright config.
- Tests: the project's pytest; `python -X dev` / `PYTHONASYNCIODEBUG=1` surface unawaited coroutines and slow callbacks.

## Bug classes
- Mutable default arguments (`def f(x=[])`) shared across calls; a function call in a default evaluated once at import.
- Late binding: lambdas/closures created in a loop all see the last value (bind with a default arg or `functools.partial`).
- Aliasing: `y = x` shares the list/dict; `[[0] * n] * m` repeats the same inner list; mutating a list while iterating it.
- `is` vs `==` (`is` only for `None` and sentinels); truthiness dropping `0` / `""` / empty containers where only `None` was meant.
- Exceptions: bare `except:` / `except Exception: pass` hiding bugs; `return` in `finally` swallowing the exception; `raise X` without `from err` losing the cause; catching `CancelledError` without re-raising.
- asyncio: `create_task()` result not kept (the loop only keeps weak references: the task can vanish), coroutine never awaited (does nothing), blocking calls (`time.sleep`, `requests`, sync DB, `open` on slow disks) inside async code, `gather` leaving the other tasks running after one fails (use `TaskGroup`).
- Datetime: naive vs aware mixed (TypeError or silent wrong offset), `utcnow()` returns naive, local time on servers, date ranges inclusive/exclusive.
- Numbers: floats for money (`Decimal` with a context, built from strings, not floats); integer division `//` vs `/`; `round()` uses banker's rounding.
- Iterators/generators consumed twice (second pass empty); `zip` silently truncating (use `strict=True`).
- Resources: files, sockets, DB connections without `with`; subprocess without timeout; `shell=True` with input.
- Injection: SQL by f-string or `%` (use parameters), `pickle` / `yaml.load` on untrusted data, `eval`.
- Imports: circular imports at module level; module-level state shared between workers/tests.
