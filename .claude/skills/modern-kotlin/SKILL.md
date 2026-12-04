---
name: modern-kotlin
description: "Current Kotlin (1.9-2.4, K2) and Android idioms (Compose BOM 2026.11, AGP 9 built-in Kotlin, KSP, coroutines/Flow): the newest, shortest way to write each pattern the project's Kotlin and AGP versions allow, what never to write (deprecated), and the rules that keep short code and Compose fast. Load BEFORE writing or reviewing any .kt/.kts file (stack-android has the depth)."
---

# Modern Kotlin

Checked 2026-12-01 against kotlinlang.org (releases, What's new 2.2-2.4.20, coding conventions, coroutines) and
developer.android.com (AGP, built-in Kotlin, KSP, Compose compiler, performance, architecture) (sources at the end).
A release newer than this file: read its What's new / release notes before using its features, never guess; tell dev
to update this file. Stable features only: anything marked experimental needs the boss's yes.

## 0. Find the versions first (every time)
- `gradle/libs.versions.toml` (or the build files): `kotlin`, `agp`, `compose-bom`, `ksp`; `gradle/wrapper/gradle-wrapper.properties`. Use only rows whose "Since" is <= those versions.
- AGP 9 with no Kotlin plugin version declared (built-in Kotlin): the Kotlin version is AGP's default, 2.2.10 on AGP 9.0-9.5 and 2.4.20 on 9.6+; 2.3/2.4 rows need the Kotlin Gradle plugin (or the compose plugin) pinned to that version.
- New project: Kotlin 2.4.21, AGP 9.5 (Gradle 9.6, JDK 17+), Compose BOM 2026.11.01 (Compose 1.12+ needs compileSdk 37 and AGP 9.2+), KSP, Navigation 3, version catalog.
- The project's own patterns win where they are consistent; never rewrite untouched code just to modernise it.

## 1. Write this, not that (Kotlin)
| Write | Not | Since |
|---|---|---|
| `for (i in 0..<n)` | `0 until n` | 1.9 |
| `Color.entries` | `Color.values()` (allocates a new array each call) | 1.9 |
| `data object Loading : UiState` | `object Loading` in a sealed hierarchy (no readable `toString`) | 1.9 |
| `sealed interface UiState`, exhaustive `when` without `else` | `open class` hierarchies + `else ->` | 1.5 |
| `@JvmInline value class UserId(val v: String)` | a raw `String` id or a wrapper that allocates | 1.5 |
| `when (x) { is Ok if (x.items.isEmpty()) -> ... }` (guard) | a nested `if` inside the branch | 2.2 |
| `break` / `continue` inside an inline lambda (`forEach`) | flags or labelled returns | 2.2 |
| `$$"""{"$schema": "$${name}"}"""` | `${'$'}` escapes | 2.2 |
| `Base64.encode(bytes)`, `HexFormat` | `android.util.Base64` / Java helpers in common code | 2.2 |
| nested `typealias` inside a class | top-level aliases only to name a nested type | 2.3 |
| `kotlin.time.Clock.System.now()`, `kotlin.time.Instant` | `System.currentTimeMillis()` math, `kotlinx.datetime.Instant` | 2.3 |
| `val city: StateFlow<String>` + `field = MutableStateFlow("")` (explicit backing field) | `private val _city = MutableStateFlow(""); val city = _city.asStateFlow()` | 2.4 |
| `context(users: UserService) fun load()` (context parameters) | context receivers (`-Xcontext-receivers`, removed) | 2.4 |
| `kotlin.uuid.Uuid` (parse, toString, random) | `java.util.UUID` in common code | 2.4 |
| `list.isSorted()`, `isSortedBy { }` | `zipWithNext().all { }` | 2.4 |

## 2. Android and Compose
- AGP 9: built-in Kotlin: remove `org.jetbrains.kotlin.android`; options in `kotlin { compilerOptions { } }`, not `android.kotlinOptions`. Compose compiler plugin `org.jetbrains.kotlin.plugin.compose` at the Kotlin version, settings in `composeCompiler { }`.
- Annotation processing with KSP (`ksp(...)`), never kapt (maintenance mode, incompatible with built-in Kotlin).
- ViewModel state: derived state from `combine(...).stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), initial)`; owned state in a `MutableStateFlow` (explicit backing field on 2.4+, a private `_state` before) updated with `update { it.copy(...) }`; expose only `StateFlow`; collect in Compose with `collectAsStateWithLifecycle()`.
- Navigation 3 (`NavDisplay`, back stack as a list) for new apps; keep Navigation 2 where the app already uses it.
- Strong skipping is on by default (Kotlin 2.0.20+): do not add `@Stable` / `@Immutable` unless the compiler cannot infer stability and `equals` is cheap.
- R8 on release (`optimization { enable = true }` on AGP 9.3+, keep rules in `src/<variant>/keepRules/*.keep`); startup / baseline profiles for startup-critical screens.

## 3. Short and fast (concise never wins over speed)
- Compose: `remember(keys) { }` for expensive work only; `derivedStateOf` (or `computedStateOf` on runtime 1.13+) for a result read often from fast-changing state; read fast-changing state in lambda modifiers (`Modifier.offset { }`, `drawBehind { }`) so only layout/draw reruns; never write state after reading it in the same composition.
- Lazy lists: `key = { it.id }` (stable, never the index) and `contentType`; `itemsIndexed`, not `indexOf` per item.
- Collections: chains of `map` / `filter` on large lists allocate a list each step: use `asSequence()` for long chains over big data, or one loop; `buildList { }` / `buildString { }` instead of repeated `+`.
- Coroutines: suspend functions must be main-safe (switch dispatcher inside, injected, never hard-coded `Dispatchers`); `ensureActive()` in long blocking loops; `async` + `awaitAll` for independent work; Flow `conflate` / `debounce` for fast producers.
- Measure on a release build (Macrobenchmark, Compose compiler reports) before adding annotations or caches.

## 4. Never write
- `kotlin-android` plugin or `kotlin-kapt` on AGP 9; `proguard-android.txt` (dropped in AGP 9); `-Xcontext-receivers`.
- `GlobalScope`, `runBlocking` in app code, hard-coded `Dispatchers.IO` inside classes (inject), catching and swallowing `CancellationException`, async work launched from a ViewModel `init`.
- Experimental features (collection literals, name-based destructuring before 2.5, full value classes) without the boss's yes.
- `!!` on data that can be null at run time (use `?:`, `requireNotNull` with a message, or a sealed state).

## Sources (checked 2026-12-01)
kotlinlang.org/docs/{releases,whatsnew22,whatsnew23,whatsnew2320,whatsnew24,whatsnew2420,coding-conventions,coroutines-basics}.html;
developer.android.com/{build/releases/gradle-plugin, build/migrate-to-built-in-kotlin, build/migrate-to-ksp, develop/ui/compose/compiler,
develop/ui/compose/performance/bestpractices, develop/ui/compose/performance/stability/strongskipping, kotlin/coroutines/coroutines-best-practices,
topic/architecture/ui-layer/state-production, topic/libraries/architecture/compose, guide/navigation/navigation-3, topic/performance/app-optimization/enable-app-optimization}.
