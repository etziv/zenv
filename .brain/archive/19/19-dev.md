# 19 Agent control: start services from the command line
## Plan
Goal: when MySQL (or any Zenv service) is down, a coding agent starts it through Zenv instead of running mysqld by hand (boss 2026-12-03: "buatkan control untuk agent ketika mysql mati karna suatu hal mereka bisa menyalakan di zenv bukan secara manual").
Steps:
1) core `control` module: request parsing (`list`, `status <q>`, `start <q>`), service matching (id, name, component kind, port; ambiguous -> error naming the candidates), reply text; unit tests on the matcher and parser.
2) core platform: named-pipe server (`serve_pipe`, local clients only, one thread per client, 64 KB request cap) and client (`call_pipe`), fallback stubs.
3) `zenvctl` console bin in src-native: resolves the Zenv home like `zenv` does, calls the pipe; `start` launches zenv.exe when it is not running and waits for the pipe (30 s). `zenv` main starts the pipe server after core init. `os::app_local`/`control_pipe` shared by both bins.
4) Studio context tells Claude Code the command (full path of zenvctl.exe next to the running exe).
5) Installer: build and ship zenvctl.exe, uninstall removes it.
Files: src-tauri/core/src/{control.rs,lib.rs,platform/windows.rs,platform/fallback.rs,studio.rs}, src-tauri/core/Cargo.toml (windows-sys features), src-native/{Cargo.toml,src/main.rs,src/os.rs,src/ctl.rs}, scripts/build-installer.mjs, installer/zenv.nsi.
Risks: the pipe is reachable by any process of this user (same trust as the user's shell; remote clients rejected, other users get no write access by the default DACL); start blocks a pipe thread for as long as the service start takes.

## Test plan
- unit (core control): match by id / exact name / kind / port / ":port"; kind matching 3 services -> error listing them; unknown -> error with the list; empty request / unknown op / missing service -> usage error; status reply text.
- unit (platform): pipe round trip in-process (server thread + client), oversized request refused, client on a missing pipe -> "not running" error kind.
- review focus: (a) Zenv not running + `zenvctl status` -> clear "Zenv is not running" exit code, no launch; (b) `start` on an already running service -> ok, says already running; (c) `start mysql` with 3 MySQL services -> names them and their ports; (d) a service that crashed (Failed) -> start works; (e) two clients at once -> both answered.
- device: the new zenv + zenvctl from target on the dev home `C:\zenv-dev` (never C:\zenv, G-026): `zenvctl list`, `status`, `start` of a stopped database there (pass: it runs, the Zenv window shows it on), `status` with Zenv closed (pass: "not running" message, exit 3), `start` with Zenv closed (pass: Zenv launches, service starts).

## Test results
- step 1: `cargo test -p zenv-core --lib control::` -> 5 passed (parser, matcher by id/name/port/kind, ambiguous kind, unknown, wire).
- step 2: 2026-12-03 blocked by Windows commit memory (47.6/48.8 GB, rustc OOM); 2026-12-04 after a reboot: `cargo test -p zenv-core --lib -- control:: database_manager::` -> pipe round trip (4 clients at once, second owner refused) and oversized/missing-pipe tests pass.
- side request (MySQL 9.7 "did not accept connections within 15s", boss 2026-12-04): cause = `ServiceManager.start` kills a server at `ready_timeout` (15 s default); mysql-error.log showed 3 starts stopped inside "InnoDB initialization has started" after a cold boot; run by hand with no limit the same data dir was ready in 8 s, then shut down cleanly (named event). Test `databases_get_time_to_recover_before_zenv_gives_up` FAILED first (left 15s, right 180s), passes after MySQL/PostgreSQL adapters return `READY_TIMEOUT`.
- step 3: `cargo build -p zenv-native --bin zenv --bin zenvctl -j 1` ok (-j 2 hit G-011). zenvctl on C:\zenv-dev: closed Zenv -> `status mysql` "Zenv is not running" exit 3; no args / `stop mysql` -> usage exit 2; running -> `list` exit 0, unknown service exit 1 with the list; `start mysql` with Zenv closed -> opened target\debug\zenv.exe detached, answered in <1 s, shell returned, Zenv kept running.
- e2e `control_e2e` (real MySQL 9.7 + Redis 8.8 from C:\zenv\bin, temp home and data, free ports): list, start by kind, start by port -> already running, status, start by :port, crash (taskkill /T, wait for the port) -> status failed -> start mysql -> probe answers; unknown kind and `stop` refused -> 1 passed (8 s). First two runs failed in the test's crash step (killed only the monitor / restarted while the dying server held the port), fixed in the test.

- final: `task.mjs check` -> build-rust OK, test-rust OK, test-native OK (2026-12-04, after removing a header comment the comment gate refused).

- final after round 2 fixes: `task.mjs check` -> build-rust OK, test-rust OK, test-native OK (2026-12-04).

## Side requests
- 2026-12-04 MySQL 9.7 does not start ("did not accept connections within 15s"): done in this task (database ready timeout 180 s), the boss's data dir recovered by one manual run + clean shutdown.

## Review fixes
- security M1 (zenvctl trusted any pipe owner; default open allowed impersonation): real (std leaves SQOS unset). Fix: `control::open_pipe` sets `security_qos_flags(SECURITY_IDENTIFICATION)`, `served_by_this_user` refuses a server whose token user SID differs (`platform::pipe_server_user_sid`).
- security L1 (other accounts could connect read-only and pin threads; one failed CreateNamedPipeW ended the accept loop): real. Fix: pipe DACL `D:P(A;;GA;;;<user SID>)` (`create_pipe`), accept loop retries every `PIPE_RETRY` instead of returning.

- qa Must 1 ("already running" while MySQL still refused connections): real (Health::Running from spawn). Fix: `ServiceManager.is_busy` (op lock held); `status` shows "busy (starting or stopping...)"; `start` on a busy service waits for it (`wait_until_settled`, 200 s) and answers from the settled state; Studio line asks for a >= 200 s command timeout.
- qa Should 2 (start stopped a running service on the same port): real (`Core.start_service` stops rivals). Fix: `start` refuses when `running_rivals` is not empty, naming the running one.
- qa Should 3 (Stop/Quit waited up to 180 s behind a start): real (op lock held through the ready loop). Fix: `stop` registers in `stop_requests` before taking the lock; the ready loop ends the start ("was stopped while it was starting").
- qa Nice 4/5/6: empty reply -> "Zenv closed the connection before answering"; names compared with spaces collapsed (`squash`); package.json restored to CRLF (and fallback.rs, mixed after an append) .
- QA's `control_qa_e2e.rs` kept as the regression test for 1-5 (comments removed, prints turned into assertions, plus a stop-during-start case).

- round 2: security L1 still open for low-integrity processes of the same user -> pipe SDDL adds `S:(ML;;NWNRNX;;;ME)`; test `the_control_pipe_admits_only_this_user_at_medium_integrity` reads the live pipe's DACL + label back (one ACE, this user; ML NWNRNX ME): pass.
- round 2 qa 7 (a panicked start/stop poisoned the op lock -> busy forever): real; `is_busy` counts only `TryLockError::WouldBlock`; test `busy_only_while_an_operation_holds_the_service_not_after_one_panicked` passes (written with the fix, not run on the old code).
- round 2 qa 8 (rival refusal also blocked a web server Zenv runs behind the front): real; refusal skipped when the adapter `supports_sites` (Core runs it behind, stops nothing). Not covered by a control test (needs Apache/Nginx e2e).
- round 2 qa 9 (racy assertion on a fast machine): the second start may answer "running" or "already running"; both accepted. The stop-during-start case proves the abort only when the start is slow (ruling below).
- after round 2: unit (10 in the changed modules) + control_e2e 1 + control_qa_e2e 3 pass with real MySQL 9.7 / Redis 8.8.

## Rulings
- The stop-during-start test does not force a hung database | making MySQL hang on demand needs a broken data dir or a debugger; the code path (`stop_requests` checked every 150 ms) is small | a regression there shows as a 3-minute Stop again
- An agent cannot start a service that shares a port with a running one | that start stops the other service, which an agent must not do silently | the agent has to ask the user to switch in Zenv
- No per-client read timeout on the pipe | after the owner-only DACL only this user's own processes can connect, and they can already stop Zenv | a buggy local client can hold one idle thread until Zenv exits
- Databases wait 180 s (`READY_TIMEOUT`) before Zenv gives up | InnoDB/PostgreSQL crash recovery after a cold boot with antivirus scanning 8 GB took over 15 s and the kill restarted it every time | a truly hung database start takes 3 minutes to report
- A separate console program `zenvctl.exe`, not flags on zenv.exe | zenv.exe is a GUI-subsystem program: PowerShell and cmd do not wait for it or show its output | one more file in the installer
- Named pipe, not a localhost HTTP port | no port to collide with the servers Zenv manages, and Windows limits it to this user and this machine | none known
- No `stop` command | the boss asked for starting a dead service; an agent stopping the boss's database is a risk nobody asked for | agents cannot stop services (add later on request)
- No PATH change; the Studio context gives the full path | Zenv only writes the user PATH for runtimes the boss picks | agents outside Studio need the path (given to the boss)
