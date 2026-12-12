# Archive — 004-evaluation-baseline

Milestone: evaluation-baseline
Shipped: 2026-12-12
Final verdict: all criteria met; project verify passed
Waves: 3  Tasks: 5 done / 5 total  Review cycles used: 1/1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The evaluation command, run offline from the repository with networking disabled, prints a report whose header names machine, ISA, CPU feature path, model and commit, and whose body shows wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy, Mozc regression accuracy and score-distribution summaries, with a separate measured section holding latency p50/p95 and peak resident memory; a second run prints byte-identical sections other than that measured section. | met | PLAN.md § Surface contract; INTENT.md § Corrections C1, § Edge coverage E1–E3, § Prohibitions N1, N4; crates/eval/tests/report_determinism.rs; .project/build/verify-ledger.jsonl (c1f0af6 project Verify, exit 0); docs/evaluation.md:180-193; nix/eval-data.nix:16-47; eval/ud-gsd-reading-sample.tsv:1-3 |
| The evaluation command's report states how many UD GSD sentences were excluded by the reading-rebuild check, every replayed keystroke line round-trips through the composer, and a committed hand-checked sample of rebuilt readings records its agreement rate. | met | eval/ud-gsd-reading-sample.tsv; crates/eval/tests/keystrokes.rs; .project/build/verify-ledger.jsonl (c1f0af6); INTENT.md § Edge coverage E4, E5 |
| The committed baseline holds the x86_64 xsmall quality and latency numbers, the small-model numbers labelled uncalibrated, and the aarch64 quality numbers from qemu emulation, each produced by the evaluation command on the unchanged current engine; rerunning the command on the same machine reproduces the committed numbers outside the measured section exactly. | met | eval/baseline/{x86_64-xsmall,x86_64-small,x86_64-xsmall-reduced,aarch64-xsmall-reduced-qemu}.txt; .project/tasks/T005-measured-baseline.md § Log; .project/review/wave-3.cycle1.md; docs/evaluation.md § 基準（baseline） |
| Evaluation data JSON is read only inside the evaluation crate, no `*.jsonl` is tracked, any tracked `*.tsv` is allow-listed, and `scripts/check-privacy.sh` passes in its strict mode against a tree that tracks `.project/`. | met | .project/build/verify-ledger.jsonl (c1f0af6); scripts/privacy-tsv-allowlist.tsv; PLAN.md § Dependency notes (SC4 interpretation); .project/tasks/T005-measured-baseline.md AC4 |
| The daily IME is unchanged and usable: workspace tests, the D-Bus harness, the Nix output check, and the privacy and provenance checks pass. | met | .project/build/verify-ledger.jsonl (c1f0af6); /tmp/claude-1000/s/310953196983/scratchpad/final-gap-1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- plan/build-recovery-322afabc4e570c6f103ca91044cc29a22f8c2c4f/review/wave-1.cycle1.md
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
- review/wave-3.cycle1.md
- tasks/T001-eval-data-readings-keystrokes.md
- tasks/T002-synchronous-replay-typing-metrics.md
- tasks/T003-complete-report-latency-docs.md
- tasks/T004-aarch64-qemu-reduced-subset.md
- tasks/T005-measured-baseline.md

## Notes

- none
