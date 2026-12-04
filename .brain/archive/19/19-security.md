# 19 Security review: zenvctl control pipe (round 2)

## Plan
Round 2: check only the 2 open findings of round 1 against the fix. No new audit.
Read: src-tauri/core/src/platform/windows.rs (create_pipe L255-277, answer_pipe L279-288, serve_pipe L290-318, current_user_sid / pipe_server_user_sid / process_user_sid / sid_string L683-735) and src-tauri/core/src/control.rs (open_pipe L156-162, served_by_this_user L165-171, call L173-190, handle / wait_until_settled for the QA changes).

Round 1 evidence still holds: a NULL-SA pipe on this PC gets `D:(A;;FR;;;WD)(A;;FR;;;AN)(A;;FA;;;SY)(A;;FA;;;BA)(A;;FA;;;<boss SID>)` with no mandatory label.

## Round 2 verdict

1. [medium] FIXED: zenvctl trusted whatever server owned the pipe name and let it impersonate the caller (`src-tauri/core/src/control.rs:L156-190`)
   - Check: `open_pipe` sets `security_qos_flags(0x0001_0000)`. That value is `SecurityIdentification << 16` = SECURITY_IDENTIFICATION, and std adds SECURITY_SQOS_PRESENT itself. A squatting server can now only identify the caller, never act as it. Before anything is written, `served_by_this_user` takes the server PID (GetNamedPipeServerProcessId), opens the process with PROCESS_QUERY_LIMITED_INFORMATION, reads TokenUser and compares the SID string with the caller's own.
   - Fails closed: any API error (for example OpenProcess refused on a protected service) returns Err, so nothing is sent. A SID mismatch returns PermissionDenied. ctl.rs launches zenv.exe only on NotFound, so a squatter cannot suppress the launch and then pass for Zenv.
   - Handles: the process and token handles are closed on every path. `sid_string` LocalFrees the SID string. The TokenUser buffer is sized by the first call and 8-byte aligned (`Vec<u64>`).
   - Case 1a (a service account impersonating the boss) and case 1b (another user feeding text to the agent) no longer work.

2. [low] PARTLY FIXED, still open: low-integrity processes of the boss's own account can still hold control threads (`src-tauri/core/src/platform/windows.rs:L255-318`)
   - Fixed: the pipe's SD is now `D:P(A;;GA;;;<boss SID>)`, protected and with one ACE. Everyone, Anonymous, other users and service accounts can no longer open it. Administrators lose their ACE, but they hold higher trust anyway. The SD is freed with LocalFree after CreateNamedPipeW, which copies it, so this is correct. The accept loop now retries every second instead of returning, so a resource spike no longer ends the control server for good.
   - Still open: the SDDL has no mandatory label, so the pipe gets the default Medium label with No-Write-Up only. A Low-IL process running as the boss matches the GA ACE and passes the integrity check for read. Examples: a protected-mode or sandboxed helper, or anything started with a low-integrity token. Opening for GENERIC_READ connects an instance, and `answer_pipe` then blocks in `read_line` with no timeout, as in round 1. The ruling ("only this user's processes can connect") is right for other accounts. It does not cover this case, which round 1 named. AppContainer and restricted-token sandboxes (Chrome renderers) stay denied: there is no ALL APPLICATION PACKAGES ACE, and the restricted-SID check fails.
   - Problem: a compromised Low-IL process of the boss opens the pipe for read in a loop and never closes. Each connection pins a Zenv thread and a pipe instance, until `zenvctl` stops answering and memory is spent. The impact is availability of zenvctl only: it cannot start, read or change anything. Once the process lets go, the retry loop recovers.
   - Fix (one string): add a label that also blocks reads from below Medium: `D:P(A;;GA;;;<SID>)S:(ML;;NWNRNX;;;ME)`. Setting a label at or below the caller's own level needs no privilege. Test: read the pipe's SDDL in a unit test (GetSecurityInfo with LABEL_SECURITY_INFORMATION) and assert the ML ACE with NR. Optionally, open it from a Low-IL token (`icacls <copy of a test exe> /setintegritylevel low`, then run it) and expect access denied.
   - If we skip it: a sandbox escape attempt running as the boss can switch zenvctl off while it holds the connections. Nothing else is affected.

QA changes (`is_busy`, `wait_until_settled`, the rival refusal): reachable only by the boss's own processes now. They add no new crossing and reopen nothing from round 1.

Rejected: (unchanged from round 1) remote clients over SMB (PIPE_REJECT_REMOTE_CLIENTS), AppContainer, injection through the query, a double mysqld start (op_lock, plus the busy wait now), the zenv.exe spawn path, StartFailed log tail, Win32 handle code, same-user slow clients.

Hardening (not counted):
- `served_by_this_user` also accepts a Low-IL server of the boss's own SID. Comparing the server token's integrity level (TokenIntegrityLevel >= Medium) would also close the text-injection variant from a Low-IL squatter (if Low-IL may create a global pipe at all; see Not checked).
- A per-client read deadline would stop even same-user silent clients from pinning threads.

Findings: high 0, medium 0, low 1
Safe to proceed: yes
Not checked: no live run by me (the dev reports the pipe round trip and e2e pass; I did not re-run them). Not tested whether a Low-IL process can connect to (finding 2) or create (hardening line) a global named pipe on this Windows build: both follow from the documented default No-Write-Up policy, not from a run.
