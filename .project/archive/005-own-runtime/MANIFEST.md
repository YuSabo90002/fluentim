# Archive — 005-own-runtime

Milestone: own-runtime
Shipped: 2026-12-13
Final verdict: all criteria met; project verify passed
Waves: 4  Tasks: 6 done / 6 total  Review cycles used: 1/1/1/1
Carried forward: 2 DOCS-AUDIT ruling(s)

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The evaluation command run against the own runtime prints the same golden score-dump hash across two runs, across the SIMD and scalar paths, between warm-cache and cold-prefill scoring, and on x86_64 and under qemu-aarch64 (charter SC2 for the own engine). | met | .project/plan/PLAN.md `## Surface contract` "evaluation command — T003"; eval/baseline/own-x86_64-xsmall-smoke.txt; eval/baseline/own-aarch64-xsmall-smoke-qemu.txt; eval/baseline/own-x86_64-xsmall-reduced.txt; eval/baseline/own-aarch64-xsmall-reduced-qemu.txt; .project/build/verify-ledger.jsonl (commits 07ef0a7, 0f58828, f4ba8d8); crates/eval/tests/golden_bits.rs; crates/runtime/src/lib.rs:5-26; crates/runtime/src/tokenizer.rs:125-137 |
| The evaluation command's comparison against the committed baseline on the same x86_64 machine shows wrong-commit rate not higher, hold rate and keystrokes until flush not higher, AJIMEE accuracy not lower and judgment latency p95 not higher, together with the score-delta distribution against the old scorer. | met | eval/baseline/own-x86_64-xsmall.txt; eval/baseline/x86_64-xsmall.txt; eval/baseline/x86_64-xsmall-remeasured.txt; eval/baseline/own-xsmall-score-delta.txt; eval/baseline/own-x86_64-xsmall-test-sweep.txt; docs/evaluation.md:247-261; .project/review/wave-3.cycle1.md |
| In the fcitx5 IME installed from the Nix package, typing with the default configuration converts and flushes through the own runtime, the D-Bus harness passes, and the old scorer is no longer selectable because it is deleted. | met | .project/plan/PLAN.md `## Surface contract` "fcitx5 IME — T006"; crates/fcitx5/tests/run-dbus-harness.sh; crates/fcitx5/tests/dbus_harness.py; crates/fcitx5/src/config.rs:162-163; crates/fcitx5/tests/config_txt.rs; .project/build/verify-ledger.jsonl (f304178, f4ba8d8); .project/review/wave-4.cycle1.md |
| The workspace contains no sweet-zenz, `sweet-zenz-pack` or `sweet-cli` crate, and `Cargo.lock` contains no candle, onnxruntime, llama.cpp, ggml or tract package. | met | Cargo.toml:3; Cargo.lock; .project/build/verify-ledger.jsonl (f4ba8d8) |
| The installed weights match their pinned SHA-256 unmodified, a prompt beyond the length bound yields a hold in a test rather than a clamped score, and the privacy, provenance and Nix output checks pass. | met | .project/build/verify-ledger.jsonl (f4ba8d8); scripts/check-nix-output.sh:18-25,102-112; crates/runtime/tests/length_bound.rs; crates/runtime/tests/tokenizer.rs; crates/runtime/src/safetensors.rs; .project/review/wave-1.cycle1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- plan/build-recovery-13b50680eb0ccce14f7fc2c961cce186839cbd71/review/wave-1.cycle1.md
- plan/build-recovery-22fb6ed3e25d2d4c7aea61a957d3a9b6d658e4c8/review/wave-1.cycle1.md
- plan/build-recovery-22fb6ed3e25d2d4c7aea61a957d3a9b6d658e4c8/review/wave-2.cycle1.md
- plan/build-recovery-41a37845b09da74424ef7e9167ece1e4d3595432/review/wave-1.cycle1.md
- plan/build-recovery-be7d0b5f7d8a4900a0dfc87df1ac3b0129c69ba6/review/wave-1.cycle1.md
- plan/build-recovery-be7d0b5f7d8a4900a0dfc87df1ac3b0129c69ba6/review/wave-2.cycle1.md
- plan/build-recovery-be7d0b5f7d8a4900a0dfc87df1ac3b0129c69ba6/review/wave-3.cycle1.md
- plan/build-recovery-ebf25b84479c898b3430ce4bf940db17155b1ba7/review/wave-1.cycle1.md
- plan/build-recovery-ee20c04ee85c41859e95b9aea7094a04b97aa43d/review/wave-1.cycle1.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- review/wave-3.cycle1.md
- review/wave-4.cycle1.md
- tasks/T001-own-runtime-crate.md
- tasks/T002-scorer-seam-length-hold.md
- tasks/T003-eval-golden-hash.md
- tasks/T004-runtime-speed-latency.md
- tasks/T005-switch-in-comparison-default.md
- tasks/T006-delete-sweet-zenz-cli-docs.md

## Notes

- none
