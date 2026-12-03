# DECISIONS and GOTCHAS (one file to search; edit in place)

## Decisions (max 3 lines per entry)

## D-001 Zenv never edits a server installation; it validates before activating [active] 2026-10-16
Decision: own config per service under `C:\zenv\etc\<service>`, staged, checked by the server's own checker, then swapped in;
every written file sits in the `managed_files` ledger with a backup. Source: docs/ARCHITECTURE.md "Key design decisions", README "Data and safety".

## D-002 No project profiles or Stacks [active] 2026-10-19
Decision: each service is switched on/off by the boss; the Projects/Stacks menu was removed. Do not reintroduce unless asked.
Source: the boss, 2026-10-19.

## D-003 A project's .env is read-only for Zenv [active] 2026-10-19
Decision: Zenv reads ports from `.env` and passes it to app programs with port vars overridden; it never writes it.
Source: the boss, 2026-10-19 ("biar baca env aja").

## D-004 Web servers on the same port run together [active] 2026-10-19
Decision: the first one started holds the port, later ones run behind it on an internal port (`Core.start_behind`); no rival swap.
Source: the boss, 2026-10-19 ("franken ya franken, apache ya apache").

## D-005 Tailscale instead of a public tunnel [active] 2026-10-21
Decision: the Cloudflare tunnel ("Share") was removed; apps open to the boss's devices through `tailscale serve` only.
Source: the boss, 2026-10-21 (the tunnel did not work for them).

## D-006 Zenv starts proxy apps' programs; detected commands need approval [active] 2026-10-31
Decision: start commands run with the web server / Start apps; a detected command waits for approval (migration 0013). Auto-start stays on
for wablast.test and retribusi-h2h.test. Source: the boss 2026-10-19, hardening 2026-10-31, "biarkan auto start aja" 2026-11-04.

## D-007 OmniRoute stays next to 9router [active] 2026-10-23
Decision: both AI routers remain installable Tools services (`ai_router.rs`), though the boss prefers 9router. Source: the boss, 2026-10-23.
Codex uses 9router: `~/.codex/config.toml` default `model_provider = "ninerouter"`, model `my-combo`, key from env `NINEROUTER_API_KEY`; OmniRoute kept as `--profile omniroute`. Source: the boss, 2026-11-16 ("ganti ke 9router").
Ask: api 9router tidak bisa dijangkau dari codex, codex tidak bisa konek router

## D-008 Windows first; macOS later [active] 2026-10-16
Decision: build and test for Windows only; a macOS port (not iOS) starts only when the boss asks. Source: the boss.

## D-009 One installer location [active] 2026-10-23
Decision: `npm run installer` copies the NSIS bundle to `installer/Zenv-setup.exe`; "pasang" means install that file into `C:\zenv`. Source: the boss, 2026-10-23.

## D-010 Studio layout: Claude to the right of the editor [active] 2026-11-06
Decision: Files | Editor | Claude | Preview with draggable splitters (saved in localStorage); the empty editor can be closed so Claude
fills the width until a file opens. Source: the boss, 2026-11-06.

## D-011 "Open in Studio" is the wide button in the app panel [active] 2026-11-06
Decision: the editor button (VS Code, ...) is the compact one beside it (`EditButtons`). Source: the boss, 2026-11-06.

## D-012 Studio chat runs the official Claude Code over pipes [active] 2026-11-06
Decision: `claude -p` in stream-json, started lazily, trimmed in Rust (`shape`), drawn by React; not a reimplementation (that would need an
API key instead of the boss's Claude login). Source: the boss asked for the VS Code-like UI "seringan mungkin", 2026-11-06.

## D-013 Model and command lists come from Claude Code itself [active] 2026-11-06
Decision: the `initialize` control request (no tokens) lists models with versions and commands (`studio_chat_catalog`); cached a day.
Source: the boss, 2026-11-06 ("opus 5.5 atau opus 5 jadi tidak jelas").

## D-014 File-type icons: a vendored subset of Material Icon Theme [active] 2026-11-06
Decision: only the SVGs mapped in `fileIcons.ts` are copied to `public/file-icons` (MIT license kept); no npm dependency. Source: the boss, 2026-11-06.

## D-015 Per-app names on the tailnet through Tailscale Services [active] 2026-11-09
Decision: an app may be a Service (`https://<svc>.<tailnet>.ts.net`, migration 0014); the port mode stays. Needs a tagged host, HTTPS
certificates and the Service defined in the admin console. Source: the boss, 2026-11-09 ("coba tailscale service tambahkan").

## D-018 No self-update for now [active] 2026-11-09
Decision: Zenv has no self-update; builds are installed by hand (D-009). Options weighed for later: token in the exe (only obscured),
DPAPI token pasted once, a public releases repo. Source: the boss, 2026-11-09 ("self update tidak perlu dulu deh, pikir nanti").

## D-019 Public GitHub repo etziv/zenv, release mode merge, version 1.0.0 [active] 2026-11-09
Decision: `etziv/zenv` is public (full history; scanned for secrets first: none); every ship pushes, opens a PR, squash-merges into main.
Source: the boss, 2026-11-09 ("repo buat publik aja dulu"), after D-016. No license file yet (all rights reserved by default).
Installers are GitHub Releases (`v1.0.0` = Zenv-1.0.0-setup.exe, 2026-11-09, the boss: "izinkan").

## D-020 Own private network (Noirlynx): a separate app; Zenv integrates it later like Tailscale [active] 2026-11-09
Decision: the boss's own Tailscale-like network (control server + public console on his Linux server, WireGuard clients) is its own app,
designed without Zenv (`docs/jaringan-privat.md`). Its client only joins the device to the network (no "open app" menu); opening a local
app stays in Zenv, which calls the client's CLI/JSON interface as it calls `tailscale serve` today. Source: the boss, 2026-11-09
("di rancangan tidak usah kamu masukan zenv", "membuka app local tetap lewat zenv, client hanya menghubunkan device dengan jaringan").
Name: Noirlynx, CLI `noirlynx` (the boss, 2026-11-10: "kasih nama sistem jaringan privat noirlynx").
Stack (the boss, same day): all Rust; console = Rust backend + React; desktop client native without a webview ("base codenya pakai rust").

## D-021 Pure Rust UI with egui/eframe instead of Tauri + WebView [active] 2026-11-18
Decision: Zenv's UI moves to egui/eframe 0.37 + wgpu (the stack of FigCraft and ArtCraft Launcher), calling `zenv-core` directly; the
Tauri shell and React UI were removed in task 18 (2026-11-23) once every module ran natively. Plan, sub-choices and risk gates: [M20](MODULES.md#m20-native-ui-egui-without-webview).
Why: Zenv + its WebView2 used ~480 MB private (measured 2026-11-18); egui has the widest ecosystem (syntect, commonmark, kittest), free licence.
Rejected: Slint 1.19 (GPL-3.0 or attribution licence, weaker terminal/editor widgets), iced 0.14 (slow releases, thinnest ecosystem).
Source: the boss, 2026-11-18 ("buat versi pure rustnya", then on the PROPOSAL card "A jangan kerjakan dulu, buat task dulu aja"), task 12.
Ask: versi pure rust, tanpa webview, ganti tauri ke egui, seperti figcraft

## D-022 The native UI keeps the current layout and design (no redesign) [active] 2026-11-18
Decision: every native (egui) screen reproduces the React screen it replaces: same layout, sections, order, texts, controls and
DESIGN.md tokens; the React UI is the visual reference until Tauri goes (M20 step 9).
Why: the boss wants the same app, only without the WebView.
Source: the boss, 2026-11-18, task 13 ("untuk uinya design layoutnya harus tetap sama lo jangan berubah").

## D-023 Studio chat trusts the app's folder: no folder-trust question before Claude Code runs [active] 2026-11-23
Decision: a message in the Studio chat starts `claude -p` in the app's project folder with its project hooks and MCP servers, without
asking whether the folder is trusted; only the model-list fetch (`studio_chat_catalog`) runs isolated (`--setting-sources user --strict-mcp-config`).
Why: a folder is only in Studio after the boss made it a Zenv app, which already says he trusts it (security finding, task 17, accepted).
Source: the boss, 2026-11-23, task 17 REVIEW card ("percayai langsung aja, kan sudah dijadikan app juga").
Ask: percayai folder, trust prompt chat, hooks proyek jalan

## Gotchas (max 30 lines; delete when no longer true)
G-001 2026-11-04 Do not put `/D=` before other NSIS flags: it must be last (`/S /D=C:\zenv`); the wrong order created a stray `C:\zenv R`. Leave out `/R`: it relaunches Zenv as the shell's child (G-003).
G-002 2026-10-19 Do not expect to rewrite the hosts file: Kaspersky refuses even elevated; appending works, so the helper only appends missing lines.
G-003 2026-11-06 Do not launch Zenv from a Claude Code shell: children inherit `CLAUDE_CODE_CHILD_SESSION` (transcripts off). Terminals and chats strip it; open Zenv from the Start menu.
G-004 2026-11-06 Do not close the boss's running Zenv to install a build: check `zenv.exe` first and ask (the boss's rule).
G-005 2026-11-09 Do not filter Claude transcript entries by type before walking `parentUuid`: `attachment` entries are links in the chain (`transcript_lines`).
G-006 2026-11-06 Do not run Vitest while a cargo build runs (also right after a Cargo.toml edit, likely rust-analyzer's rebuild): workers time out ("Timeout waiting for worker"); rerun once it settles.
G-007 2026-11-06 The windows-gnu link prints `.rsrc merge failure: multiple non-default manifests`; the app still builds and runs.
G-011 2026-11-19 Do not debug rustc "crate `X` required in rlib format", "can't find crate", "invalid metadata files" or "only metadata stub found for `std`" as code: the cause is Windows commit memory running out ("failed to mmap ... paging file is too small (os error 1455)", shown in full output; task 14: 2.9 GB commit free with Chrome, WSL, llama-server and mysqld running). Build with `-j 1`, which passed; `-j 2` also failed then. Again task 16 (2026-11-23, 1.2-2.4 GB free with VS Code 8 GB, Android Studio/Gradle 3.7 GB): `can't find crate` / `invalid metadata files` too; rerunning until it links passed, and at 10:57 the shortage also crashed dwm.exe and WebView2.
G-012 2026-11-16 Do not debug Codex "router unreachable" as a network bug first: OmniRoute and 9router both default to port 20128, so Codex set to the other router gets `401 Invalid API key` (proven with curl on `/v1/responses`); check which router owns 20128 and `model_provider` in `~/.codex/config.toml`.
G-013 2026-11-18 Do not leave `task.mjs init-repo` [setup] commits on local `main` before a merge-mode ship: the PR squashes them, the ship's `pull --ff-only` then fails silently and local `main` misses the task (task 12; fixed with `git merge origin/main`, boss "sync"); again after tasks 13, 14 and 15. Lasting fix (task 15, 2026-11-23): after the merge, when `git diff origin/main main` is empty, `git reset --keep origin/main` so the next ship fast-forwards).
G-010 2026-11-09 Do not start Zenv's servers (mysqld from `C:\zenv\bin`) from a shell: they outlive the session and Zenv's own Start fails "port in use" (STATUS open issue 2026-11-09: mysqld 9.7 on 3306).
G-014 2026-11-18 Do not use eframe's wgpu renderer for the native UI: it idled at 441-462 MB private on this PC, glow at 57 MB (task 13).
G-015 2026-11-18 Do not screenshot a native window with CopyFromScreen after SetForegroundWindow: Windows refuses the focus and you capture another app; use PrintWindow(hwnd, dc, 2) (task 13).
G-016 2026-11-19 Do not open an egui `show_viewport_immediate` window while the eframe root window is hidden: eframe 0.37 paints hidden windows from `new_events` without an event loop, the window is never created and egui panics "the user callback was never called", killing Zenv (task 14, `C:\zenv-dev\logs\zenv.log`). The tray panel uses `show_viewport_deferred` with shared state instead.
G-017 2026-11-23 Tried syntect colours on a 1 MB file in the native editor (egui TextEdit): ~13 ms per keystroke per 100 KB (500 KB: 64 ms) and 2.6 s to open 1 MB (release, task 15 `typing_frame_time_by_file_size`); colour only up to 100 KB (`COLOUR_MAX`).
G-018 2026-11-23 Do not judge egui frame times from an egui_kittest Harness: it always turns accesskit on (1 MB file: 170 ms vs 15 ms); time `Context::run_ui` + `tessellate` on a bare Context (task 15).
G-019 2026-11-23 Do not expect UI Automation / screen readers in a second egui window: eframe 0.37 (glow) calls `init_accesskit` only for the root viewport (`glow_integration.rs` ~382), so Studio and the tray panel have no tree; drive them by keyboard in device tests (task 15).
G-020 2026-11-23 Do not judge Studio terminal colours in a Zenv started from a Claude Code shell: it inherits `NO_COLOR=1` and Claude Code draws plain text; clear `NO_COLOR` and the `CLAUDE*` variables before launching (task 16, `$env:NO_COLOR` in the tool shell).
G-021 2026-11-23 Do not SendKeys into a Studio window right after the Alt tap that wins SetForegroundWindow: egui still sees Alt, so `.` arrives as Alt+. (PSReadLine inserted `exit`); wait ~700 ms and send only when GetForegroundWindow is Studio, else the keys land in the boss's app (task 16).
G-022 2026-11-23 Do not use `consume_key(Modifiers::NONE, Key::Enter)` to mean "plain Enter" in egui 0.37: `matches_logically` ignores Shift when the pattern lacks it, so Shift+Enter is consumed too (chat sent instead of a new line; test `shift_enter_is_a_new_line_and_enter_sends`, task 17). Check `!i.modifiers.shift` first.
G-023 2026-11-23 Do not combine `TextEdit::frame(..)` with `TextEdit::margin(..)` in egui 0.37: the margin is ignored when a frame is given (`text_edit/builder.rs` ~693); put the margin in the frame's `inner_margin` (task 17).
G-024 2026-11-23 Do not query or click inside an `egui::Area` in egui_kittest right after it appeared or changed size: it is laid out a frame at the old pivot and kittest keeps that node rect for a few frames, so the click lands on nothing; step `AREA_SETTLE` (6) frames first (task 17, `tests/chat.rs`).
G-025 2026-11-23 Do not fake `Shared.live` in a chat unit test right after `Chat.end`: the real `studio-chat` worker handles `Op::End` later and `live.take()` removes the fake one (failed 3/40); wait until `live` is `None` first (task 18, `a_mode_picked_between_turns_survives_the_restart`).
G-026 2026-11-23 Do not test an NSIS installer with `/S /D=<drive root>` (or any /D NSIS may drop) on a PC with a real install: without `AllowRootDirInstall true` NSIS ignores it and installs into the default folder; a test build killed the boss's Zenv and services in C:\zenv (task 18 qa). Test builds default to `%TEMP%\<PRODUCTNAME>` now; snapshot C:\zenv before and after.
G-027 2026-12-03 Do not hunt a white Zenv window in the app code: on this PC (one monitor on the NVIDIA T1000, Intel UHD 770 beside it) eframe's glow (OpenGL) picked the Intel GPU; egui kept painting frames (`ZENV_LOG=trace`: `current_cumulative_pass_nr` rising) but nothing reached the screen. Fix: `HKCU\Software\Microsoft\DirectX\UserGpuPreferences` value `C:\zenv\zenv.exe` = `GpuPreference=2;` (set 2026-12-03, proven by a PrintWindow capture with the full Dashboard); `ZENV_LOG=debug` logs `opengl renderer:` to show which GPU is in use.
Ask: zenv blank putih, layar putih saat dibuka, jendela kosong
G-009 2026-11-09 Do not register Windows scheduled tasks yourself: auto mode refuses it as persistence (task 3); hand the boss the command.
G-008 2026-11-06 Do not hardcode Claude model ids: the alias `haiku` already resolved to `claude-haiku-5-5`; use the catalog (D-013).

## Archived decisions ([archive](archive/DECISIONS.md))
- D-016 Private GitHub repo etziv/zenv, release mode merge, version 1.0.0 (superseded)
- D-017 Self-update with an encrypted read-only token (superseded)
