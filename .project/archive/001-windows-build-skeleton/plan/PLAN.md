# Plan — fluentim for Windows M001 windows-build-skeleton: clang-cl cross-build of the pinned engine with a parity probe, WinBoat VM access, typing-route spike and the ruled Linux doc fixes (branch gsd-path/M001)

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `set -o pipefail; t=$(mktemp -d) && w=$(nix build .#parity-probe-windows --no-link --print-out-paths) && bash scripts/check-windows-output.sh "$w" && bash scripts/tests/check-windows-output-test.sh "$w" && bash scripts/tests/windows-floor-guard-test.sh && bash scripts/tests/parity-compare-test.sh && bash scripts/tests/parity-format-test.sh && bash scripts/tests/vm-preflight-test.sh && out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && { nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" > "$t/harness.txt" 2>&1; cat "$t/harness.txt"; grep -qx 'ALL PASSED' "$t/harness.txt"; } && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh`

<!-- Runs once at ship in a fresh sidecar at the reviewed commit. It covers
     SC1/SC2 (Windows build, import/output rule E1, floor guard E2), the
     offline halves of SC3/SC4 (preflight fixtures, compare and format tests
     E3/E4) and SC7 (workspace tests with the bundle env as the repo sets it,
     D-Bus harness `ALL PASSED`, check-privacy, plus the existing nix-output,
     inference-libs and provenance checks). The VM-dependent criteria SC3,
     SC4, SC5 are proven by the live runs recorded in the T002, T003 and T004
     Logs (INTENT C4); the project verify does not need the VM. -->

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — risk burn-down: clang-cl cross-build of the pinned engine, VM SSH access, Linux doc fixes

Goal: T001 burns the plan-invalidating assumption: one pure Nix command on Linux cross-builds a Windows x86_64 parity probe from the pinned mitsume-engine (mitsume-ggml + ggml) with clang-cl / MSVC ABI and static CRT, keeps the AVX2/FMA/F16C floor with a build-time guard that rejects native-arch and AVX-512 flags, imports only System32 DLLs, and leaves the Linux workspace, D-Bus harness and privacy check green. If the bridge AVX-512 VNNI kernels cannot be compiled by flags alone, T001 records the failing compile as evidence and blocks with `NEEDS-ORCHESTRATOR` for the owner's fallback ruling (charter MSVC-on-VM route) — no C++ source edit, no rev change, no mingw; wave 2 is then re-planned through build recovery. In parallel, T002 delivers the owner's WinBoat SSH steps and the read-only preflight (proven live once the owner has applied the steps, INTENT C4), and T005 lands the six ruled Linux doc fixes. The three tasks share no files.
Review depth: full

## Wave 2 — walking skeleton on the VM: parity check and typing-route spike

Goal: T003 runs the end-to-end slice: Linux command → Nix-built Windows probe copied to the WinBoat VM over SSH → run there → candidates byte-identical to the Linux probe for every fixed reading, with the VM's `cpu features:` line recorded. T004 proves the automated typing route: an SSH-triggered on-demand interactive scheduled task types `fluentim 123` into a Notepad window it opened and reads it back through UI Automation, and records the AppContainer/virtualization status of Notepad and Edge and which session received the keys. Both consume T002's preflight and SSH alias; T003 also consumes T001's probe outputs. A parity mismatch or an unreachable desktop session is recorded verbatim as evidence and escalated, never normalised away.
Review depth: full

## Surface contract

### Windows probe Nix build — T001

Criteria: SC1, SC2
Entry: `nix build .#parity-probe-windows --no-link --print-out-paths` on the x86_64-linux host, then `bash scripts/check-windows-output.sh <out>`
States: empty — before the first build there is no store path and `check-windows-output.sh` without an argument prints its usage and exits 2; loading — nix prints the clang-cl/lld-link compile and link progress of ggml, the bridge and the Rust crates; error — a native-arch or AVX-512 flag on a ggml/bridge compile line stops the build with `windows-floor-guard: forbidden flag <flag>`, a non-system DLL import makes `check-windows-output.sh` print `check-windows-output: NG <dll>` and exit 1, and (fallback case) the clang-cl diagnostics of the AVX-512 VNNI kernels are recorded in the T001 Log; success — the store path holds only `bin/fluentim-parity-probe.exe` and the licence files, and `check-windows-output.sh` lists every imported DLL and ends with `check-windows-output: ok`
Walkthrough:
1. Run `w=$(nix build .#parity-probe-windows --no-link --print-out-paths)` and `find "$w" -type f`; see only the `.exe` and `share/licenses/*.txt`, with no `.dll`, `.lib`, `.h` or `.pdb`.
2. Run `bash scripts/check-windows-output.sh "$w"`; see the import list (KERNEL32 and other System32 DLLs only, no VCRUNTIME/MSVCP/ucrtbase/api-ms-win-crt) and `check-windows-output: ok`.
3. Run `bash scripts/tests/windows-floor-guard-test.sh`; see each forbidden flag rejected by the guard and the injected `-march=native` build fail with the guard's message.
4. Read `git diff` of the milestone: `nix/mitsume.nix` keeps `engineRev`/`engineHash`, no file of the engine source is edited in the repository, and the only change to mitsume-ggml's build is the Nix-side substitution in `nix/windows-toolchain.nix`.

### VM SSH setup steps — T002

Criteria: SC3
Entry: `docs/windows-vm.md` (the owner follows it once), then `bash scripts/vm/preflight.sh` from the repository root on Linux
States: empty — compose file without the `127.0.0.1:2222:22` entry or without 22 in `USER_PORTS`: preflight prints `vm-preflight: NG …` and the re-apply steps, exit 1; loading — preflight prints one `vm-preflight: check …` line per check as it runs (compose entries, loopback-only listener, key login, password login disabled); error — each failing check prints `vm-preflight: NG <reason>` and the re-apply steps pointing to `docs/windows-vm.md`, exit 1; success — every check passes and the last line is `vm-preflight: ok`, exit 0
Walkthrough:
1. Read `docs/windows-vm.md`; it gives the compose entries, OpenSSH Server install with automatic start, key setup, `PasswordAuthentication no`, the `fluentim-vm` ssh alias and the backup copy of the edited compose file, without any password or key material.
2. With the owner's steps applied, run `bash scripts/vm/preflight.sh`; see `vm-preflight: ok`.
3. Copy the compose file to a temporary file without the `127.0.0.1:2222:22` line and run `FLUENTIM_VM_COMPOSE=<tmp> bash scripts/vm/preflight.sh`; see `vm-preflight: NG` and the re-apply steps, exit 1, and the real compose file unchanged.

### parity check command — T003

Criteria: SC4
Entry: `bash scripts/vm/parity-check.sh` from the repository root on Linux
States: empty — preflight fails (VM down or steps not applied): the command prints the preflight NG lines and re-apply steps and exits 1 without copying anything; loading — it prints the build, copy (`parity-check: copy …`), VM run and Linux run steps; error — a byte difference prints `parity-check: MISMATCH reading <n>` with the first differing Linux and Windows lines and exits 1, and a missing `cpu features:` line in the VM output prints `parity-check: NG no cpu features line`; success — it prints the VM's `cpu features: …` line and `parity-check: identical (10 readings)` and exits 0
Walkthrough:
1. Run `bash scripts/vm/parity-check.sh` with the VM up; see the VM `cpu features:` line (no `avx512f`) and `parity-check: identical (10 readings)`.
2. Open the saved Linux and Windows outputs named in its output; see the same `== compared ==` section byte for byte and no score in it.
3. Run `bash scripts/tests/parity-compare-test.sh`; see CRLF and BOM variants reported as mismatches.

### Linux fcitx5 docs — T005

Criteria: SC6
Entry: `docs/input-log.md`, `docs/install.md`, `docs/walkthrough.md`, `docs/m008-mitsume.md` and the `## User rulings` table of `.project/research/DOCS-AUDIT.md`
States: empty — n/a (the four documents exist); loading — n/a (static documents); error — a document still states the stale claim (no learning, no learning-store row, no `learn` key, summary line without `learn = on`, no learning walkthrough, M008 record without the annotation); success — each document states what its fix-doc ruling requires and the six DOCS-AUDIT rows show `T005` as Planned
Walkthrough:
1. Read `docs/input-log.md`: the log is separate from local learning, with a link to `docs/learning.md`, and nothing says learning or logs leave the machine.
2. Read the file-location table of `docs/install.md`: a learning-store row `$XDG_STATE_HOME/fluentim/learn` links `docs/learning.md`.
3. Read `docs/walkthrough.md`: the config table has a `learn` row, the summary-line example contains `stable_k = 1, learn = on, log = off`, and a learning walkthrough section with its record template exists.
4. Read `docs/m008-mitsume.md`: the original M008 text is unchanged and an added annotation says the IME later began calling `commit` for local learning.
5. Read `.project/research/DOCS-AUDIT.md` `## User rulings`: queue 4, 6, 8, 10, 11 and 12 show `T005`.

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC2 | T001 | AC2 |
| SC3 | T002 | AC1 |
| SC4 | T003 | AC1 |
| SC5 | T004 | AC1 |
| SC6 | T005 | AC1 |
| SC7 | T001 | AC6 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T001 | scripts/tests/check-windows-output-test.sh |
| E2 | T001 | scripts/tests/windows-floor-guard-test.sh |
| E3 | T003 | scripts/tests/parity-compare-test.sh |
| E4 | T003 | scripts/tests/parity-format-test.sh |
| E7 | T004 | scripts/tests/typing-spike-test.sh |
| E8 | T004 | scripts/tests/typing-spike-cleanup-test.sh |

## Dependency notes

- T003 → T001 (data): T003 builds `.#parity-probe` and `.#parity-probe-windows` and parses the probe's stdout format (`== compared ==` marker, `reading`/`candidate` lines, `cpu features:` header line) exactly as T001's Interface contract defines them. A reviewer sees the flake outputs and the format in T001's landed `flake.nix` and `crates/parity/src/main.rs`.
- T003 → T002 (data): T003 runs `scripts/vm/preflight.sh` and reaches the VM through the `fluentim-vm` ssh alias (`FLUENTIM_VM_SSH`) with the exit-code and output contract defined in T002.
- T004 → T002 (data): the same preflight script and ssh alias contract.
- T005 has no dependency: it edits only four docs. T001 and T002 are independent of each other (disjoint files; T002 needs no Windows binary).
- T003 and T004 run in the same wave with disjoint files and disjoint VM directories (`fluentim-dev\parity` and `fluentim-dev\typing-spike` under the VM user's profile), so their live runs do not collide.
