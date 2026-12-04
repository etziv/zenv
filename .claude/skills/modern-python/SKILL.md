---
name: modern-python
description: "Current Python (3.9-3.15) idioms: the newest, shortest way to write each pattern the project's requires-python allows, modern typing, asyncio and packaging (pyproject.toml, uv, ruff), what never to write (removed modules, deprecated APIs), and the rules that keep short code fast. Load BEFORE writing or reviewing any .py file or pyproject.toml."
---

# Modern Python

Checked 2026-12-01 against docs.python.org What's New 3.9-3.15, devguide.python.org/versions, the library docs and
packaging.python.org; uv and ruff docs for tooling (sources at the end). A release newer than this file: read its What's
New before using its features, never guess; tell dev to update this file.

## 0. Find the version first (every time)
- `pyproject.toml` `requires-python` (its lower bound is your ceiling), else `.python-version`, else `python --version`. Use only rows whose "Since" is <= that version.
- New project: Python 3.14 or 3.15 (3.10 is end of life since 2026-10), `pyproject.toml` with `[project]`, managed with `uv` (`uv init`, `uv add`, `uv run`, `uv lock`), linted and formatted with `ruff` (its `target-version` follows `requires-python`).
- The project's own patterns win where they are consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `list[int]`, `dict[str, int]` | `typing.List`, `typing.Dict` | 3.9 |
| `s.removeprefix("v")`, `a \| b` for dicts, `zoneinfo.ZoneInfo("Asia/Jakarta")`, `@functools.cache` | slicing by `len`, `{**a, **b}`, pytz, `lru_cache(maxsize=None)` | 3.9 |
| `int \| None`, `isinstance(x, int \| str)` | `Optional[int]`, `Union[...]` | 3.10 |
| `match cmd: case {"op": "add", "n": n} if n > 0: ...` | if/elif chains that unpack structures | 3.10 |
| `@dataclass(slots=True, kw_only=True)`, `zip(a, b, strict=True)` | hand-written `__init__`/`__slots__`, silent length mismatches | 3.10 |
| `-> Self`, `tomllib.load(f)`, `StrEnum`, `datetime.UTC`, `e.add_note(...)` | `TypeVar` bound to the class, a toml dependency, `str, Enum` | 3.11 |
| `async with asyncio.TaskGroup() as tg: tg.create_task(...)` | `gather()` / loose `create_task()` | 3.11 |
| `async with asyncio.timeout(5):` | `asyncio.wait_for` | 3.11 |
| `except* ValueError` with `ExceptionGroup` | collecting errors by hand from concurrent tasks | 3.11 |
| `def first[T](xs: Iterable[T]) -> T`, `class Box[T]:`, `type Point = tuple[float, float]` | `TypeVar` / `Generic[T]` / `TypeAlias` boilerplate | 3.12 |
| `@typing.override`, `itertools.batched(it, 100)`, `Path.walk()` | nothing / manual chunking / `os.walk` + `Path` | 3.12 |
| `@warnings.deprecated("use g")`, `copy.replace(p, y=3)`, `TypeIs`, `ReadOnly[...]` in TypedDict | manual `warnings.warn`, `dataclasses.replace` only for dataclasses, `TypeGuard` | 3.13 |
| forward references without quotes (annotations are lazy) | `"ClassName"` strings, `from __future__ import annotations` | 3.14 |
| `except TimeoutError, ConnectionError:` (no `as`) | brackets when nothing is bound | 3.14 |
| t-strings `t"SELECT ... {name}"` for safe templating, `from compression import zstd`, `uuid.uuid7()` | f-strings into SQL/HTML, third-party zstd | 3.14 |
| `lazy import json` (module level), `frozendict`, `[*row for row in rows]` | imports inside functions only to defer cost, `MappingProxyType` copies, nested comprehensions to flatten | 3.15 |

## 2. Short and fast (concise never wins over speed)
- Measure first: `timeit`, and the profiler (3.15: `profiling.sampling` / `profiling.tracing`; older: `cProfile`). A better algorithm or data structure beats micro-tweaks.
- Membership in a loop: build a `set` / `dict` once (O(1)), never `x in some_list` inside a loop over another large list.
- Strings: `"".join(parts)`, never `+=` in a loop (quadratic); bytes: `bytearray`.
- Queues: `collections.deque` (O(1) at both ends), not `list.pop(0)` / `insert(0, x)`; counting: `Counter`; grouping: `defaultdict(list)` (faster than `setdefault`).
- Comprehensions and generator expressions over manual append loops (inlined since 3.12); a generator when the data is streamed once, a list when it is reused.
- Prefer builtins and the standard library (C code) over hand-written loops: `sum`, `min`, `max`, `any`, `all`, `sorted(key=...)`, `itertools`.
- I/O-bound work: `asyncio` with a `TaskGroup`; CPU-bound: processes, or the free-threaded build (supported since 3.14, ~5-10% single-thread cost) after measuring.

## 3. Never write
- `asyncio.get_event_loop()` outside a running loop (error since 3.14): `asyncio.run()`, `get_running_loop()` inside coroutines; event-loop policies (removed in 3.16).
- `datetime.utcnow()` / `utcfromtimestamp()` (deprecated 3.12): `datetime.now(datetime.UTC)`.
- Removed modules: `distutils`, `imp`, `asyncore`, `asynchat` (3.12); `cgi`, `cgitb`, `crypt`, `imghdr`, `pipes`, `telnetlib`, `nntplib`, `uu`, `xdrlib`, `lib2to3` and the other 3.13 "dead batteries"; `typing.io` / `typing.re`.
- `return` / `break` / `continue` inside an `except*` block (SyntaxError: set a variable, return after the `try`); inside `finally` (SyntaxWarning 3.14); setup.py-only packaging; `license = {text = ...}` (use `license = "MIT"`); an upper bound in `requires-python`.
- Bare `except:` or `except Exception: pass`; mutable default arguments (`def f(x=[])`); string-built SQL or shell commands.

## Sources (checked 2026-12-01)
docs.python.org/3/whatsnew/3.9 .. 3.15.html, devguide.python.org/versions, docs.python.org/3/library/{asyncio-eventloop,collections}.html,
docs.python.org/3/faq/programming.html, packaging.python.org/en/latest/guides/writing-pyproject-toml, docs.astral.sh/uv, docs.astral.sh/ruff.
