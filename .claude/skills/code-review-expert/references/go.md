# Go: bug classes

## Analysers
- `go vet ./...` (copylocks, defers, errorsas, httpresponse, loopclosure, lostcancel, printf, unusedresult, waitgroup, timeformat, testinggoroutine).
- `go test -race ./...`: finds races only in code the tests actually run; add a concurrent test for the path you suspect.
- staticcheck (community, `staticcheck ./...` in addition to vet) if the project uses it: SA1012 nil Context, SA2000 `WaitGroup.Add` inside the goroutine, SA4006 value never read (often a missed error check), SA5000 write to a nil map, SA5001 `defer Close` before the error check.
- `govulncheck ./...` for known-vulnerable dependencies (install needs the boss's yes).

## Bug classes
- Errors: discarded with `_`, checked after the value is used, wrapped without `%w` (callers' `errors.Is` fails), shadowed `err` in an inner scope, a typed nil pointer returned as a non-nil `error` interface.
- Goroutines: no way to stop (leak on every request), started without a `context` that is cancelled, `WaitGroup.Add` inside the goroutine, results sent on an unbuffered channel nobody reads after a timeout (blocked forever).
- Data races: a map written from several goroutines without a mutex (fatal), shared `err` or counters, slices appended from goroutines, send on a closed channel, close by the receiver.
- Loop variables: captured by goroutines/closures only before Go 1.22 (check go.mod).
- Nil: write to a nil map (panic), method on a nil pointer receiver, nil interface vs interface holding nil.
- HTTP: `resp.Body` not closed (connection leak) or closed before the error check; the default client without timeout; handlers that keep writing after `http.Error` without `return`.
- Context: `context.Background()` inside a request path (no cancellation), cancel function not called (lostcancel), values passed by context that should be parameters.
- Slices: `append` aliasing (two slices share the backing array after a sub-slice), `range` copying large structs or taking `&v`, out-of-range on empty input.
- Time: `time.Now()` compared across machines, `time.Parse` without a zone, `Sub` across DST in local time, timers/tickers not stopped.
- Copying structs that hold a `sync.Mutex` (copylocks); value receivers on types with pointer-receiver methods.
- `math/rand` for tokens or keys: use `crypto/rand`.
- SQL: string-built queries (use `?`/`$1` placeholders), `rows` not closed, `rows.Err()` not checked.
