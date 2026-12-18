---
id: T003
title: Linux から Windows 版プローブと束を SSH で VM に写して動かし、決まった読みの候補が Linux 版の出力とバイト単位で同じことを確かめて、VM の cpu features の行を出す一致確認コマンドを作り、VM で実際に確かめる
wave: 2
deps: [T001, T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - scripts/vm/parity-check.sh
  - scripts/tests/parity-compare-test.sh
  - scripts/tests/parity-format-test.sh
---

# T003 — Linux から Windows 版プローブと束を SSH で VM に写して動かし、決まった読みの候補が Linux 版の出力とバイト単位で同じことを確かめて、VM の cpu features の行を出す一致確認コマンドを作り、VM で実際に確かめる

## Context

Program SYNTHESIS § Conversion-parity check (SC6 of the program): a small probe depending only on fluentim-mitsume, seeded from `fluentim-mitsume-probe`'s fixed reading list, built for Linux and Windows from the same engine and bundle derivations; outputs compared byte-for-byte, the Windows run executed over SSH; same thread count and MXCSR state on both sides. § CPU-floor guard: the probe prints `fluentim_mitsume::cpu_features()` on the VM, and the VM walkthrough records the guest CPU flags (the VM passes the AVX-512-capable host CPU through, so the run itself cannot catch an ISA leak; the build-time guard of T001 does). T001 delivers `.#parity-probe` and `.#parity-probe-windows` with the stdout format below; T002 delivers the read-only preflight and the `fluentim-vm` ssh alias. INTENT C4: the orchestrator asks the owner to start the VM with the SSH steps applied, then this task runs the check live and records its output as evidence. INTENT E4/C2: "同じ候補" means the same surfaces in the same order; scores are never compared. INTENT N5 (dismissed): the only inputs are the fixed public reading list and the model bundle — no typed text, learn or log files go to the VM.

## Approach

- `scripts/vm/parity-check.sh` (no arguments, repository root): run `scripts/vm/preflight.sh` first and stop with its output on failure; build `.#parity-probe`, `.#parity-probe-windows` and `.#mitsume-v1-nano` (`nix build --no-link --print-out-paths`); copy the `.exe` and the four bundle files (dereferencing the store symlinks) to `fluentim-dev\parity\` in the VM user's profile with `scp`, skipping bundle files whose SHA-256 on the VM already matches (≈180 MB); run the Windows probe over `ssh` with the remote bundle path and capture its stdout as raw bytes to a local file (no text-mode conversion, no `tr`, no `iconv`, no `dos2unix`); run the Linux probe on the store bundle into a second file; keep both files under a printed local directory (e.g. `$(mktemp -d)`), never inside the repository.
- Comparison (INTENT E3): extract the bytes after the line `== compared ==\n` from each file and compare with `cmp` — byte-for-byte, no normalisation of line endings, BOM, Unicode form or whitespace. A CRLF or BOM difference is a mismatch. On mismatch print `parity-check: MISMATCH reading <n>` plus the first differing line from each side, exit 1. Missing marker on either side → `parity-check: NG no compared section in <side>`, exit 1. The VM output must contain a `cpu features: ` line; print it verbatim (`parity-check: vm cpu features: …`); its absence → `parity-check: NG no cpu features line`, exit 1. Success prints `parity-check: identical (<N> readings)` with N counted from the `reading ` lines, exit 0.
- `scripts/vm/parity-check.sh --compare <linux-output> <windows-output>`: a mode that runs only the comparison and the cpu-features check on two local files (no build, no VM) so the tests can feed fixtures.
- The remote run sets nothing beyond what the probe sets itself (threads 1, MXCSR 0x1F80 inside the probe). Remote commands go through the VM's default `cmd.exe`; quote Windows paths accordingly. Do not use the VM's directories of T004 (`fluentim-dev\typing-spike`).
- `scripts/tests/parity-compare-test.sh` (offline, INTENT E3): fixture pairs through `--compare` — identical → exit 0 and `identical`; CRLF in the Windows side → MISMATCH; UTF-8 BOM at the start of the compared section → MISMATCH; one candidate surface changed → MISMATCH naming that reading; candidate order swapped → MISMATCH; differing header lines (`cpu features`, `backend`) with identical compared sections → identical; missing `cpu features:` line → NG. It also runs the real Linux probe on `.#mitsume-v1-nano` and checks its output has no `\r` and does not start with a BOM.
- `scripts/tests/parity-format-test.sh` (offline, INTENT E4): runs the real Linux probe and checks that the compared section consists only of `reading <n>: context … reading …` and `  candidate <i>: <surface>` lines, that no line anywhere contains `score` or an 8-hex-digit score field, that readings 0..9 all appear in order, and that two fixture outputs differing only in a score-like header line still compare identical through `--compare`.
- Evidence (INTENT C4): with the VM reachable, run `bash scripts/vm/parity-check.sh` and paste its full output into the Log, including the VM `cpu features:` line. If the run reports a MISMATCH, record both outputs' differing lines and stop with `NEEDS-ORCHESTRATOR: Windows and Linux probe candidates differ — readings: <n list>`; never weaken the comparison to make it pass. If the VM is not up, stop with `NEEDS-ORCHESTRATOR: owner must start the VM with docs/windows-vm.md applied`.

## Interface contract

- Flake outputs: `packages.x86_64-linux.parity-probe` → `$out/bin/fluentim-parity-probe` (Linux x86_64); `packages.x86_64-linux.parity-probe-windows` → `$out/bin/fluentim-parity-probe.exe` (Windows x86_64, MSVC ABI, static CRT). Both built from the same `mitsumeFor pkgs` engine/ggml sources; the bundle is `packages.x86_64-linux.mitsume-v1-nano`.
- CLI: `fluentim-parity-probe <BUNDLE_DIR>` (exactly one argument, the directory with `config.json`, `vocab.json`, `lexicon.dict`, `model.safetensors`). Exit 0 on success; on error a message on stderr starting `fluentim-parity-probe: ` and exit 1; wrong argument count prints `usage: fluentim-parity-probe BUNDLE_DIR` on stderr and exits 2.
- Stdout format (UTF-8, `\n` only, no BOM, no trailing spaces, no score anywhere):
  ```
  tool: fluentim-parity-probe
  cpu features: <fluentim_mitsume::cpu_features().join("+")>
  backend: <Mitsume::backend()>
  threads: 1
  k: 5
  == compared ==
  reading <n>: context <context:?> reading <reading:?>
    candidate <i>: <candidate surface>
  ```
  The `reading`/`candidate` block repeats for n = 0..9 in `PROBE_READINGS` order, candidates in engine order (i from 0). The compared section is every byte after the line `== compared ==\n` to end of output; nothing machine-dependent appears in it.
- `scripts/vm/preflight.sh` — no arguments; run from the repository root. Environment: `FLUENTIM_VM_COMPOSE` (default `$HOME/.winboat/podman-compose.yml`), `FLUENTIM_VM_SSH` (ssh destination, default `fluentim-vm`). Prints one `vm-preflight: check <name>` line per check; on success the last line is `vm-preflight: ok` and the exit status is 0; on any failure it prints `vm-preflight: NG <reason>` lines followed by the re-apply steps and exits 1. Read-only.
- SSH destination: `ssh "${FLUENTIM_VM_SSH:-fluentim-vm}" <command>` reaches the VM user over key login on 127.0.0.1:2222; the remote default shell is `cmd.exe`; relative `scp` paths resolve under the VM user's profile directory. Consumers keep their remote files under `fluentim-dev\<their name>` in that profile.

## Intent coverage

- SC4

## Acceptance criteria

1. SC4: run from Linux with the VM up, `bash scripts/vm/parity-check.sh` copies and runs the Windows probe on the VM and prints `parity-check: identical (10 readings)` — the candidates for every fixed reading are byte-identical to the Linux probe output — and the VM output's `cpu features:` line is printed; the full output is recorded in the Log.
2. Held-out E3 (ruling: both probes write UTF-8 with LF line endings and no BOM; the comparison is byte-for-byte with no normalization, and a CRLF or BOM difference counts as a mismatch): `scripts/tests/parity-compare-test.sh` passes, showing CRLF and BOM variants reported as MISMATCH, a changed or reordered candidate reported as MISMATCH, and the real Linux probe output free of `\r` and BOM.
3. Held-out E4 (ruling: parity compares each reading's candidate surfaces and their order only; scores are not part of the compared output, so the probe prints scores, if at all, outside the compared section): `scripts/tests/parity-format-test.sh` passes, showing the compared section holds only reading and candidate-surface lines with no score, and that header-only differences compare identical.
4. The script fails (exit 1, no copy) when the preflight fails, and never writes into the repository or under `~/.winboat`.

## Verify

```bash
set -o pipefail; bash scripts/tests/parity-compare-test.sh && bash scripts/tests/parity-format-test.sh && t=$(mktemp -d) && bash scripts/vm/parity-check.sh > "$t/parity.txt" 2>&1; s=$?; cat "$t/parity.txt"; test $s -eq 0 && grep -qx 'parity-check: identical (10 readings)' "$t/parity.txt" && grep -q '^parity-check: vm cpu features: ' "$t/parity.txt"
```

Heavy: no

## Log

- 2026-12-18 — created by planner
