# Kotlin, Android, Compose: bug classes

## Analysers (use what the project has; new installs need the boss's yes)
- `./gradlew lint` (or `lintRelease`; not part of a normal build, so run it), `./gradlew testDebugUnitTest`; detekt (community, `./gradlew detekt`) if configured.
- Compose compiler reports for stability problems; StrictMode in debug for disk/network on the main thread.

## Bug classes
- Coroutines: catching `Exception` / `Throwable` swallows `CancellationException` (the coroutine keeps running after cancel: rethrow it or catch specific types like `IOException`); `GlobalScope` or a custom scope never cancelled (leak, work after the screen is gone); `runBlocking` on the main thread; hard-coded `Dispatchers` making code untestable; blocking calls (`Thread.sleep`, sync I/O) without `withContext(ioDispatcher)`; long loops without `ensureActive()`.
- Flow: collecting in `lifecycleScope.launch` without `repeatOnLifecycle` (collects in the background), `collectAsState` instead of `collectAsStateWithLifecycle`, a cold flow started per collector (duplicate network calls: `stateIn`/`shareIn`), exposing `MutableStateFlow`.
- State: ViewModel holding a `Context` / `View` / `Activity` (leak); state kept in the Activity lost on rotation or process death (use `SavedStateHandle` for what must survive); one-off events as `StateFlow` replayed after rotation.
- Null safety: platform types `T!` from Java APIs assumed non-null (NPE at run time), `!!` on data that can be null, `lateinit` read before init, `as` casts that throw (use `as?`).
- Compose: side effects in composition instead of `LaunchedEffect` / `DisposableEffect`; `LaunchedEffect(Unit)` that should restart when a key changes; `remember` without keys holding stale values; unstable lambdas/collections causing needless recomposition; lazy list items without stable `key` (state on the wrong row).
- Android lifecycle and permissions: work started in `onCreate` without cancellation; runtime permissions not re-checked; `PendingIntent` without `FLAG_IMMUTABLE`; exported components by accident; `Intent` extras trusted.
- Data: Room queries on the main thread, migrations missing (crash on upgrade), `Long`/`Int` overflow on ids/timestamps, `Double` for money (use `Long` minor units or `BigDecimal`).
- Time: `System.currentTimeMillis()` for intervals (use `SystemClock.elapsedRealtime()`), device time zone vs server UTC.
- Equality: `data class` with arrays (reference equality), `==` vs `===`, mutable properties in `data class` used as map keys.
