# Archive — 001-windows-build-skeleton

Milestone: windows-build-skeleton
Shipped: 2026-12-19
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 5 done / 5 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| Windows probe Nix build: one Nix command on Linux produces a Windows x86_64 probe executable from the pinned mitsume-engine rev with no diff to engine inference code, and a dependency listing of the executable shows only Windows system DLLs. | met | nix/windows-toolchain.nix:49,102,174-181; nix/parity-probe.nix:124; scripts/check-windows-output.sh; scripts/tests/check-windows-output-test.sh; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry, commit ff9694731c3e0c15cf67aea0bf1fc1a37059585c, exit 0) |
| Windows probe Nix build: the ggml and bridge compiles use the AVX2/FMA/F16C floor with no native-arch flag and no global AVX-512 enablement, and a deliberately injected native-arch flag makes the build fail; if the AVX-512 VNNI kernels cannot be compiled by flags alone, the build failure is recorded as evidence and the milestone stops for the fallback ruling instead of any source edit. | met | nix/windows-toolchain.nix:88,174-181; nix/windows-floor-guard.sh; scripts/tests/windows-floor-guard-test.sh; .project/tasks/T001-windows-parity-probe-build.md (Log, compile_commands evidence); .project/review/wave-1.cycle1.md (VNNI warning) |
| VM SSH setup steps: following the written steps on the WinBoat VM gives key-based SSH on 127.0.0.1:2222, and the preflight reports success while the entries are present and prints the re-apply steps when the compose entry is removed. | met | docs/windows-vm.md; scripts/vm/preflight.sh; scripts/tests/vm-preflight-test.sh; .project/tasks/T002-vm-ssh-steps-preflight.md (orchestrator Verify) |
| Parity check command: run from Linux, it copies and runs the Windows probe on the VM and reports that the candidates for every fixed reading are byte-identical to the Linux probe output; the VM output includes the `cpu_features()` line. | met | scripts/vm/parity-check.sh; scripts/tests/parity-compare-test.sh; scripts/tests/parity-format-test.sh; crates/parity/src/lib.rs; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry) |
| Typing spike: from Linux over SSH, a key sequence typed into Notepad on the VM through the scheduled-task helper is read back by UI Automation as the expected text, and the AppContainer/virtualization status of Notepad and the SC1 browser is recorded. | met | scripts/vm/typing-spike.sh:69,100-101; scripts/vm/typing-spike-helper.ps1; scripts/tests/typing-spike-test.sh; scripts/tests/typing-spike-cleanup-test.sh; .project/tasks/T004-vm-typing-spike.md (Log, orchestrator Verify) |
| Linux fcitx5 docs: docs/input-log.md, docs/install.md, docs/walkthrough.md and the M008 record state what the six fix-doc rulings require, and DOCS-AUDIT.md marks queue 4, 6, 8, 10, 11 and 12 as planned. | met | docs/input-log.md:3; docs/install.md:108; docs/walkthrough.md:341,353,594,867; docs/m008-mitsume.md:11,59; .project/research/DOCS-AUDIT.md (User rulings) |
| The Linux workspace tests pass, the D-Bus harness prints `ALL PASSED`, and `scripts/check-privacy.sh` passes. | met | /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry); /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-capability-map.md
- research/evidence-codebase.md
- research/evidence-domain.md
- research/evidence-pitfalls.md
- research/evidence-similar.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-windows-parity-probe-build.md
- tasks/T002-vm-ssh-steps-preflight.md
- tasks/T003-vm-parity-check.md
- tasks/T004-vm-typing-spike.md
- tasks/T005-linux-docs-learning-fixes.md

## Notes

- none
