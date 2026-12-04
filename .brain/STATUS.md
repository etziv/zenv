# STATUS (edit the lines that change, max 40 lines)

Updated: 2026-11-23

## Current state
- Adopted into the kit 2026-11-09: ARCHITECTURE, BRIEF, MODULES, FLOWS, DECISIONS, DESIGN written from the code; approved by the boss 2026-11-09.
- Verify (as of 2026-11-23, task 18): build-rust, test-rust, test-native only; tsc/Vitest left with React.
- Installed build in `C:\zenv` (as of 2026-11-23): native Zenv 1.0.0 from task 18's installer, at the boss's request after the qa incident; DB hashes and every data folder identical before/after, DB copy in `backups\before-native-2026-11-23`, ZenvTest leftovers removed. All services have autostart off (switched on by hand, as before).
- Git: GitHub `etziv/zenv` (public since 2026-11-09), release mode merge (D-019); history before 2026-11-09 is not in git.

## Next steps
- Vaultwarden on the tailnet: live 2026-11-09 (`svc:vaultwarden`, this PC `tag:server`; reached from another device). From this PC use
  `vaultwarden.localhost` (tagged, not `autogroup:member`). DOMAIN follows the tailnet name via `D:\Hanif\vaultwarden\sync-domain.ps1` and the
  scheduled task "Vaultwarden tailnet domain" (logon + 15 min, proven 2026-11-09). `SIGNUPS_ALLOWED` false.
- Task 19 (2026-12-04): `zenvctl.exe` (F-009) and databases getting 180 s to come up are in git; `C:\zenv` still runs the 2026-11-23 build until `npm run installer` is rebuilt and installed (boss asked first). Boss agents outside Studio need the zenvctl line in their own instructions.
- Native UI (M20): steps 1-8 in tasks 13-17; step 9 (task 18, 2026-11-23): bin `zenv`, own NSIS installer `installer/zenv.nsi`, Tauri shell and React deleted. Left: install it over C:\zenv.
- Native chat (task 17): not yet run in the real window: MCP toggle, palette terminal screens; a "/" chip that ignored clicks once (not reproduced).

## Open issues
- Possible bug (found by qa 2026-11-09, unfixed): `ServiceManager.running_rivals` also returns non-web services, so `Core.start_service`
  can pick a database on the same port as a web server's front (`rivals.first()`); the front then forwards nothing. Only when a database shares the web port.
- No automated test for the tray panel (M18).
- 2026-11-09: Start MySQL 9.7 failed "port 3306 in use by mysqld.exe": Zenv's own mysqld (same `--defaults-file`, started 2026-11-06,
  parent process gone) outlived its Zenv; shut down with `mysqladmin shutdown`. Likely cause: started by hand from a Claude shell, not by Zenv:
  a second leftover, MySQL 8.0 on 3307 (`eda3640f…` my.ini), was started 2026-11-06 13:28 by a Claude Code bash command (its parent): the ebphtbv3 project's test database (`ebphtb_v3_*_test`).
  Shut down 2026-11-09 (`mysqladmin shutdown`, 0 clients); the boss: "nyalakan lagi lewat zenv" (Zenv service "MySQL 8.0").
- Code signing undecided; self-update postponed (D-018).
- 2026-11-09 16:14: MySQL 9.7 (3306) crashed, exception 0x80000003 inside `ALTER TABLE document_requirements ADD confirmation_id`
  (ebphtbv3 migration 2026_04_20_041149; its phpunit.xml sets no DB_PORT, so tests use 3306 while 3307 is down). A MySQL 9.7 bug in the
  in-place ALTER; InnoDB recovers on the next start. 45 "redo log ... increase innodb_redo_log_capacity" warnings that day (heavy test load).
