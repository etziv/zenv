---
name: modern-go
description: "Current Go (1.20-1.27) idioms: the newest, shortest way to write each pattern the module's go.mod allows, the go fix modernizers that apply them automatically, what never to write (deprecated), and the rules that keep short code fast. Load BEFORE writing or reviewing any .go file or go.mod."
---

# Modern Go

Checked 2026-12-01 against go.dev release notes 1.21-1.27, go.dev/doc/toolchain, pkg.go.dev, go.dev/doc/pgo and
go.dev/doc/diagnostics (sources at the end). A release newer than this file: read its release notes before using its
features, never guess; tell dev to update this file.

## 0. Find the version first (every time)
- `go.mod` `go 1.N` line = the language version the compiler enforces (`toolchain` is only a suggestion). Use only rows whose "Since" is <= 1.N; never raise the `go` line on your own (it forces every user of the module to upgrade).
- New module: latest stable (1.27 on 2026-12-01); `go mod init` writes `go 1.(N-1).0` by design.
- After writing code on Go 1.26+, run `go fix ./...` (the modernize suite) and review its diff; it can drop comments inside replaced loops, and `omitzero` changes JSON output.
- The project's own patterns win where they are consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that
| Write | Not | Since |
|---|---|---|
| `errors.Join(e1, e2)` | a hand-built multi-error type | 1.20 |
| `min(a, b)`, `max(a, b, c)`, `clear(m)` | if/else, delete loop | 1.21 |
| `slices.Contains`, `slices.Index`, `slices.Sort`, `slices.SortFunc(s, func(a, b T) int { return cmp.Compare(a.X, b.X) })` | hand loops, `sort.Slice` | 1.21 |
| `log/slog` (`slog.Info("saved", "id", id)`) | `log.Printf` for structured logs | 1.21 |
| `sync.OnceValue(func() T { ... })` | `sync.Once` + a package variable | 1.21 |
| `context.WithoutCancel`, `context.AfterFunc`, `WithTimeoutCause` | goroutines watching `ctx.Done()` by hand | 1.21 |
| `for i := range n` | `for i := 0; i < n; i++` | 1.22 |
| per-iteration loop variables (drop `x := x`) | copying the loop variable | 1.22 |
| `mux.HandleFunc("GET /items/{id}", h)` + `r.PathValue("id")` | a router dependency for method + path params | 1.22 |
| `math/rand/v2` (`rand.N(10)`, `rand.IntN`) | `math/rand` + `rand.Seed` | 1.22 |
| `cmp.Or(a, b, "default")`, `slices.Concat(a, b)`, `reflect.TypeFor[T]()` | first-non-zero chains, nested appends | 1.22 |
| iterators `func(yield func(T) bool)` (`iter.Seq[T]`); `maps.Keys(m)`, `slices.Collect`, `slices.Sorted(maps.Keys(m))` | returning a slice only to range over it | 1.23 |
| `for line := range strings.Lines(s)`, `strings.SplitSeq`, `FieldsSeq` | `strings.Split` when you only range (allocates a slice) | 1.24 |
| `for b.Loop() { }` in benchmarks | `for i := 0; i < b.N; i++` | 1.24 |
| `os.OpenRoot(dir)` for paths from users | `filepath.Join` + manual `..` checks | 1.24 |
| `json:",omitzero"`, `t.Context()`, `runtime.AddCleanup`, generic type aliases | `omitempty` on structs/time, `SetFinalizer` | 1.24 |
| `wg.Go(func() { ... })` | `wg.Add(1)` + `go func() { defer wg.Done() ... }()` | 1.25 |
| `new(expr)`, e.g. `Age: new(yearsSince(born))` | a temp variable only to take its address | 1.26 |
| `if e, ok := errors.AsType[*NotFound](err); ok` | `var e *NotFound; errors.As(err, &e)` | 1.26 |
| generic methods; promoted fields set in a literal `T{x: 1}` | a free generic function next to the type; nested embedded literal | 1.27 |
| `encoding/json/v2` + `jsontext` for new code; `uuid` package; `strings.CutLast` | v1 quirks workarounds, a UUID dependency | 1.27 |
| `any` | `interface{}` | 1.18 |

## 2. Short and fast (concise never wins over speed)
- Preallocate when the size is known: `make([]T, 0, n)`, `make(map[K]V, n)`.
- Build strings with `strings.Builder` (`+=` in a loop is quadratic); `SplitSeq` / `Lines` instead of `Split` when ranging.
- Iterators avoid intermediate slices; but collect once if you range the same data several times.
- `sync.Pool` only for temporary objects shared by concurrent users (like `fmt`'s buffers), `New` returning pointers; never as a free list inside a short-lived object.
- Use typed atomics (`atomic.Int64`) over `atomic.AddInt64` on plain ints.
- Measure, do not guess: `go test -bench` with `b.Loop`, pprof (CPU, heap; block and mutex profiles are off by default), the execution tracer. For a service, commit a production CPU profile as `default.pgo` in the main package (PGO is on by default, typically 2-14%).
- Go 1.25+ sets GOMAXPROCS from the container CPU limit: do not hard-code it.

## 3. Never write
- `io/ioutil` (`os.ReadFile`, `os.WriteFile`, `io.ReadAll`, `os.ReadDir`, `os.MkdirTemp`, `os.CreateTemp`); `rand.Seed` (no-op since 1.24); `interface{}`; `reflect.PtrTo` (`PointerTo`); `runtime.SetFinalizer` (`AddCleanup`); cipher OFB/CFB modes; `ReverseProxy.Director` (`Rewrite`); `tls.Config.Rand`.
- Ignored errors (`_ =` on a call that can fail) and `panic` for expected failures; return `error` and wrap with `fmt.Errorf("...: %w", err)`.
- Goroutines without a way to stop (pass a `context.Context`, wait with `wg.Go` / `errgroup`).

## Sources (checked 2026-12-01)
go.dev/doc/go1.21 .. go1.27, go.dev/doc/devel/release, go.dev/doc/toolchain, pkg.go.dev/{errors,io/ioutil,sync},
pkg.go.dev/golang.org/x/tools/go/analysis/passes/modernize, go.dev/doc/pgo, go.dev/doc/diagnostics.
