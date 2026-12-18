# Review — wave 2, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: Immutable patch — recorded commits inspected with git show/git diff in the review sidecar at 7147b01a6f43ba4ab5fb4b4746b81935be1d4aff.

## T003 — Linux から Windows 版プローブと束を SSH で VM に写して動かし、決まった読みの候補が Linux 版の出力とバイト単位で同じことを確かめて、VM の cpu features の行を出す一致確認コマンドを作り、VM で実際に確かめる: pass

- ✅ Identity — landing 9e9f3ac13a746f296614ea0689e678375b23de23 has parent 266417052ac28a195f3097feb68a32ce8cd8d087 = task `base`; blobs of scripts/vm/parity-check.sh (fef9cc29), scripts/tests/parity-compare-test.sh (c126c06c), scripts/tests/parity-format-test.sh (17313eba) at the landing commit equal those at review HEAD 7147b01.
- ✅ T003/AC1 — orchestrator Verify (sidecar task-t003-verify) pass, exit 0: output shows `vm-preflight: ok`, bundle hashes unchanged on the VM, `copying fluentim-parity-probe.exe`, `running the Windows probe on fluentim-vm`, linux/windows outputs 3631 bytes each, `parity-check: vm cpu features: avx+avx2+f16c+fma`, `parity-check: identical (10 readings)`; full live output recorded in the Log (INTENT C4). scripts/vm/parity-check.sh:191-253 copies (scp) and runs the .exe over ssh, captures stdout raw into a mktemp dir, compares with `cmp` (lines 93-101).
- ✅ T003/AC2 — the Verify chain runs `bash scripts/tests/parity-compare-test.sh &&` before the live check, so exit 0 proves it passed; the test covers CRLF compared section and whole-file CRLF (lines 68-72), BOM → MISMATCH reading 0 (line 75), changed and swapped candidate → MISMATCH reading 1 (lines 79-82), and the real Linux probe free of `\r` and BOM (lines 128-149). parity-check.sh:40-48 extracts bytes by offset with `tail -c`, no normalisation.
- ✅ T003/AC3 — `bash scripts/tests/parity-format-test.sh &&` is in the same passing chain; it checks only reading/candidate lines in the compared section (line 50), no `score` or 8-hex field (lines 71-76), readings 0..9 in order (line 81), and a score-like header line compares identical (lines 90-95).
- ✅ T003/AC4 — parity-check.sh:157-163 runs preflight first and exits 1 with `NG preflight failed (nothing copied)` before any ssh/scp; parity-compare-test.sh:97-119 stubs ssh/scp/ss and asserts exit 1, scp never called, `git status` unchanged. Outputs go to `mktemp -d` (lines 64, 188); no write path under `~/.winboat` exists in the script.

- ✅ T003/IF1 — consumed as specified: parity-check.sh:167-174 builds `.#parity-probe .#parity-probe-windows .#mitsume-v1-nano` and uses `bin/fluentim-parity-probe`, `bin/fluentim-parity-probe.exe` and the bundle out path; Verify built and ran all three.
- ✅ T003/IF2 — parity-check.sh:231 and :242 invoke the probe with exactly one bundle-directory argument (`bundle` on the VM, `$BUNDLE` locally) and treat non-zero exit as failure (lines 233-247).
- ✅ T003/IF3 — the comparison keys on the line `== compared ==` and reads `cpu features: ` from the header before it (parity-check.sh:42-47, 86); Verify shows both 3631-byte outputs parsed and 10 `reading ` lines counted; parity-format-test.sh checks the real probe against this format.
- ✅ T003/IF4 — parity-check.sh:157 runs `bash scripts/vm/preflight.sh` with no arguments from the repo root and gates on its exit status; Verify shows `vm-preflight: ok` as last preflight line.
- ✅ T003/IF5 — remote commands use `ssh "${FLUENTIM_VM_SSH:-fluentim-vm}"` with cmd.exe syntax and relative scp paths under `fluentim-dev/parity` (parity-check.sh:33-35, 192-231).
Warnings (non-blocking):
- The VM keeps `%USERPROFILE%\fluentim-dev\parity\` (exe and bundle) as the hash-checked cache the Approach describes.

Contract violations (blocking):
- none — commit touches only the three declared files plus its task file; task-file diff changes only `status`, `agent`, `base` and appends Log entries.

## T004 — Linux から SSH で、その場限りの対話型スケジュールタスクを起こし、補助の台本が自分で開いた Notepad に本物の仮想キーで「fluentim 123」を打って UI Automation で読み戻し、Notepad と Edge が AppContainer・MSIX 仮想化のどちらかとキーを受けたセッションを記録して、タスクを消す打鍵経路の試作を VM で確かめる: pass

- ✅ Identity — landing c2fec8784d0f50394c1a29b4dca78ae6beb23d1c has parent 9e9f3ac (T003 landing), not the recorded base 266417052a; all four declared files are absent at base and created whole by the patch (base+patch blobs = landing blobs), T003 touches none of them, and the landing blobs (typing-spike.sh fd1a5971, typing-spike-helper.ps1 e9855628, typing-spike-test.sh 3af15bbc, typing-spike-cleanup-test.sh 4c6e7b20) equal review HEAD 7147b01.
- ✅ T004/AC1 — orchestrator Verify (sidecar task-t004-verify) pass, exit 0; the chain starts with `bash scripts/tests/typing-spike-test.sh &&`, which requires exit 0 of scripts/vm/typing-spike.sh and the `typing-spike: readback "fluentim 123"` line (typing-spike-test.sh:31). The Log records the run result: `readback: fluentim 123`, session `helper_session_id: 2` Active rdp, `desktop_locked: no`; Notepad `notepad_package: Microsoft.WindowsNotepad_11.2609.11.0_x64__8wekyb3d8bbwe`, `notepad_appcontainer: no`; Edge `edge_package: none`, `edge_appcontainer: no` (existing process inspected read-only; recorded output also in the Verify tail).
- ✅ T004/AC2 — typing-spike-test.sh passed in the Verify chain; it byte-compares the readback field to `fluentim 123` with `cmp` (lines 34-44). Helper types with `SendInput` VK+scan codes and `dwFlags = 0`/KEYUP only (typing-spike-helper.ps1:219-225), loads layout `00000409` (line 596), and checks foreground == own window before every key (line 613).
- ✅ T004/AC3 — Verify tail shows `typing-spike: FAIL refused: notepad already running`, `typed: no`, the pre-opened Notepad's UIA `read: text:` empty, then `close: notepad_saved: no`, `notepad_restore_state_left: none`, `typing-spike-cleanup-test: PASS`; the test queries `schtasks /query` for the prefix (cleanup-test.sh:58). Helper refuses before opening anything when any Notepad process/window exists (helper:557-566).
- ✅ T004/AC4 — typing-spike.sh:69 creates with `/sc once /st 00:00 ... /it /f`, `/ru %COMPUTERNAME%\%USERNAME%`, no password argument; Verify's `! grep -niE '/rp'` over runner and cleanup test passed; deletion via `spike_task_delete` in the EXIT trap with INT/TERM/HUP → exit 130 (lines 131-132), plus after success (line 93).

- ✅ T004/IF1 — typing-spike.sh:134 runs `bash scripts/vm/preflight.sh` with no arguments from the repo root (cd at line 125) and stops with exit 1 on failure.
- ✅ T004/IF2 — typing-spike.sh:29,36-37 uses `ssh "${FLUENTIM_VM_SSH:-fluentim-vm}"` with cmd.exe commands and relative scp paths under `fluentim-dev\typing-spike` (lines 53-56, 88-89); it does not use T003's `parity` directory.
Warnings (non-blocking):
- Coder-reported VM side effects during development (deleting Notepad TabState/WindowState files that named only its own fluentim-typing-spike temp files, ending two Notepad processes its own test had opened) clean up the coder's own artifacts and are consistent with E8 and N2; the owner's pre-existing `.bak` state file was reported untouched. Reported only by the coder, not independently checked (no VM access in review).
- Edge was already running, so Edge facts come from the existing main process read-only (`edge_package: none`, `edge_appcontainer: no`) rather than a helper-started instance; the Approach permits this.

Contract violations (blocking):
- none — commit touches only the four declared files plus its task file; task-file diff changes only `status`, `agent`, `base` and appends Log entries.

## Intent coverage

### SC4 — Parity check command: run from Linux, it copies and runs the Windows probe on the VM and reports that the candidates for every fixed reading are byte-identical to the Linux probe output; the VM output includes the `cpu_features()` line.: pass
- ✅ T003 orchestrator Verify output: copies and runs the Windows probe on fluentim-vm, `parity-check: identical (10 readings)` from a byte `cmp` of the compared sections, `parity-check: vm cpu features: avx+avx2+f16c+fma` from the VM output. E3 (held-out): parity-compare-test.sh passed in that Verify (CRLF/BOM → MISMATCH, real probe no `\r`/BOM). E4 (held-out): parity-format-test.sh passed in that Verify (compared section only reading/candidate lines, no score, header-only difference identical).

### SC5 — Typing spike: from Linux over SSH, a key sequence typed into Notepad on the VM through the scheduled-task helper is read back by UI Automation as the expected text, and the AppContainer/virtualization status of Notepad and the SC1 browser is recorded.: pass
- ✅ T004 orchestrator Verify output and Log: `readback: fluentim 123` through the on-demand `/it` scheduled-task helper and UIA TextPattern; Notepad recorded as packaged MSIX, not AppContainer; Edge recorded as unpackaged, main process not AppContainer. E7 (held-out): typing-spike-test.sh passed (exact byte compare). E8 (held-out): typing-spike-cleanup-test.sh passed (no spike task, helper Notepad gone, nothing saved, refusal with existing Notepad and its text empty). N2 (judgment): observed `/it`, no `/rp` (grep in Verify passed), `/sc once /st 00:00` past trigger, `schtasks /delete /f` in EXIT trap, cleanup test found no prefixed task — no persistent auto-run task or stored password.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T004 coder deleted its own Notepad session-restore files and ended its own leftover Notepad processes on the VM (reported only, consistent with E8/N2).
