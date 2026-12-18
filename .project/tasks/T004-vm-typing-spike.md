---
id: T004
title: Linux から SSH で、その場限りの対話型スケジュールタスクを起こし、補助の台本が自分で開いた Notepad に本物の仮想キーで「fluentim 123」を打って UI Automation で読み戻し、Notepad と Edge が AppContainer・MSIX 仮想化のどちらかとキーを受けたセッションを記録して、タスクを消す打鍵経路の試作を VM で確かめる
wave: 2
deps: [T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - scripts/vm/typing-spike.sh
  - scripts/vm/typing-spike-helper.ps1
  - scripts/tests/typing-spike-test.sh
  - scripts/tests/typing-spike-cleanup-test.sh
---

# T004 — Linux から SSH で、その場限りの対話型スケジュールタスクを起こし、補助の台本が自分で開いた Notepad に本物の仮想キーで「fluentim 123」を打って UI Automation で読み戻し、Notepad と Edge が AppContainer・MSIX 仮想化のどちらかとキーを受けたセッションを記録して、タスクを消す打鍵経路の試作を VM で確かめる

## Context

Program SYNTHESIS § Automated typing checks in the VM (confidence low — wave-1/M001 spike): an SSH-triggered interactive scheduled task (`schtasks /create … /it`, run as the autologon user) starts a test helper in the user's desktop session; it sends real virtual-key/scan-code input with `SendInput` (never `KEYEVENTF_UNICODE`) and reads results through UI Automation; results are copied back over SSH. SSH sessions run in a non-interactive session and cannot type into the desktop (evidence-domain § SSH sessions cannot type into the desktop; evidence-pitfalls § same). dockur's unattended install sets up autologon, so a console session exists at boot (evidence-domain § dockur's unattended install sets up autologon). QMP `send-key` is the fallback because WinBoat holds the single QMP socket (evidence-domain § QMP send-key…). Still unknown and to be recorded here: which session receives SendInput while WinBoat's RDP session is active, lock-screen/autologon state, and whether Windows 11 Notepad and the SC1 browser (Microsoft Edge, preinstalled) are AppContainer or MSIX-virtualized hosts (decides the later learn-store write mode, program SYNTHESIS § Learn store). T002 delivers the read-only preflight and the `fluentim-vm` ssh alias. INTENT C4: the run is live against the owner's VM and its output is the evidence.

## Approach

- `scripts/vm/typing-spike.sh` (Linux runner, no arguments, repository root): run `scripts/vm/preflight.sh` and stop on failure; copy `scripts/vm/typing-spike-helper.ps1` to `fluentim-dev\typing-spike\` in the VM user's profile; create an on-demand interactive task for the logged-on VM user, run it, poll over SSH for the helper's result file with a timeout (e.g. 120 s), copy the result back, delete the task, remove the remote helper and result files, and print the result. Exit 0 only when the read-back equals `fluentim 123` exactly; otherwise print `typing-spike: FAIL <reason>` and exit 1. The task is deleted on every path (success, failure, timeout, interrupt — use a trap).
- Judgment prohibition N2 (SC5) — Must not: leave a persistent auto-run task or a stored Windows password on the VM. Detail: the reviewer checks that the helper's scheduled task runs only on demand in the logged-on session, stores no password (`/it`, no `/rp`), and is removed after the spike. So: a unique task name with a fixed prefix (e.g. `fluentim-typing-spike-<random>`), `/it`, `/ru` the current VM user, never `/rp`, a one-time trigger that cannot fire again on its own (e.g. `/sc once` with a start date in the past), started with `schtasks /run`, deleted with `schtasks /delete /f`.
- `scripts/vm/typing-spike-helper.ps1` (Windows PowerShell 5.1, launched by the task with `-NoProfile -ExecutionPolicy Bypass -File`): refuse and write a `refused: notepad already running` result without typing if any Notepad process or window exists before it starts (INTENT E8; Windows 11 Notepad opens files as tabs in an existing window, so this is the only safe way to never type into a window it did not open); start its own new Notepad with an empty document, identify the new top-level window by the process it started (or the unique title of a fresh temp file it created), bring it to the foreground, make sure no IME composition is active for that window (e.g. activate the en-US layout `00000409` for the typing, or verify direct-input mode; the product's IMM32 veto does not cover this test helper but prefer layout/TSF-neutral means), send `fluentim 123` with `SendInput` using US virtual-key codes and scan codes (never `KEYEVENTF_UNICODE`, never clipboard, never `WM_CHAR`), wait briefly, read the document text back through UI Automation (`System.Windows.Automation`: TextPattern/ValuePattern of the edit element) and close only that window without saving (end its own process, then verify no save prompt and no saved file remains). Record in a UTF-8 result file: `readback`, the helper's session id and the console/RDP state of sessions (`query session` output), whether the desktop was locked, Notepad's package identity (package full name or `none`) and AppContainer token flag of its process, the same two facts for `msedge.exe` (start it minimised and close only the instance it started, under the same "refuse if already running" rule, or record `not checked: edge already running`), and the Windows build number.
- Session/RDP pitfall: if SendInput reaches no window (WinBoat RDP owns the desktop, or the desktop is locked), record the observed session state and the empty read-back as evidence and stop with `NEEDS-ORCHESTRATOR: SendInput from the interactive task did not reach Notepad — readings: QMP send-key fallback | owner unlocks console session`; do not switch to QMP inside this task.
- `scripts/tests/typing-spike-test.sh` (live, INTENT E7): runs `scripts/vm/typing-spike.sh` and checks exit 0, a read-back of exactly `fluentim 123` (byte compare, no trimming beyond the single trailing newline of the result line), and that the recorded result contains the session, Notepad and Edge fields.
- `scripts/tests/typing-spike-cleanup-test.sh` (live, INTENT E8): after a run, `schtasks /query` over SSH finds no task with the spike prefix, no Notepad process started by the helper remains (by the PID it recorded), and the remote `fluentim-dev\typing-spike` directory holds no helper or result file; then it opens a Notepad itself through a separate on-demand interactive task (same N2 rules, deleted afterwards), runs `scripts/vm/typing-spike.sh` again and checks that it exits 1 with `refused: notepad already running` and typed nothing into that window (its UIA text is still empty), and finally closes the Notepad it opened.
- Runner output: exit 0 with a line `typing-spike: readback "fluentim 123"` and the recorded fields as `typing-spike: <field>: <value>` lines; exit 1 with `typing-spike: FAIL <reason>` (including `refused: notepad already running`).
- Evidence (INTENT C4): paste both test outputs and the printed result into the Log (no credentials). If the VM is not up, stop with `NEEDS-ORCHESTRATOR: owner must start the VM with docs/windows-vm.md applied`.

## Interface contract

- `scripts/vm/preflight.sh` — no arguments; run from the repository root. Environment: `FLUENTIM_VM_COMPOSE` (default `$HOME/.winboat/podman-compose.yml`), `FLUENTIM_VM_SSH` (ssh destination, default `fluentim-vm`). Prints one `vm-preflight: check <name>` line per check; on success the last line is `vm-preflight: ok` and the exit status is 0; on any failure it prints `vm-preflight: NG <reason>` lines followed by the re-apply steps and exits 1. Read-only.
- SSH destination: `ssh "${FLUENTIM_VM_SSH:-fluentim-vm}" <command>` reaches the VM user over key login on 127.0.0.1:2222; the remote default shell is `cmd.exe`; relative `scp` paths resolve under the VM user's profile directory. Consumers keep their remote files under `fluentim-dev\<their name>` in that profile.

## Intent coverage

- SC5

## Acceptance criteria

1. SC5: from Linux over SSH, `bash scripts/vm/typing-spike.sh` types the key sequence into Notepad on the VM through the on-demand interactive scheduled-task helper and UI Automation reads back the expected text; the Log records the run output with the AppContainer/MSIX-virtualization status of Notepad and of Edge (the SC1 browser) and the session that received the keys.
2. Held-out E7 (ruling: the spike types the ASCII sequence `fluentim 123` — US virtual keys, no IME active — into a new empty Notepad document and the UI Automation read-back must equal exactly `fluentim 123`): `scripts/tests/typing-spike-test.sh` passes against the VM.
3. Held-out E8 (ruling: the helper opens its own new Notepad window and closes it without saving; it never types into a window it did not open, and the scheduled task is deleted after the run): `scripts/tests/typing-spike-cleanup-test.sh` passes against the VM — no spike task remains, the helper's Notepad is gone and nothing was saved, and with a Notepad already open the helper refuses without typing into it.
4. N2: the task is created with `/it` and without `/rp`, cannot trigger again by itself, and is deleted on every exit path.

## Verify

```bash
set -o pipefail; bash scripts/tests/typing-spike-test.sh && bash scripts/tests/typing-spike-cleanup-test.sh && ! grep -niE '(^|[[:space:]])/rp([[:space:]]|$)' scripts/vm/typing-spike.sh scripts/tests/typing-spike-cleanup-test.sh
```

Heavy: no

## Log

- 2026-12-18 — created by planner
