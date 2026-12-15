# Archive — 006-prefix-cutoff

Milestone: prefix-cutoff
Shipped: 2026-12-16
Final verdict: all criteria met; project verify passed
Waves: 3  Tasks: 6 done / 6 total  Review cycles used: 1/1/1
Carried forward: 2 DOCS-AUDIT ruling(s)

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The evaluation command, run offline from the repository with networking disabled, builds the pinned mitsume-engine and loads the pinned mitsume-v1-nano files whose hashes match the Nix pins, and a second run on the same machine with the same arguments (Mitsume's quality pass at 1 thread) prints byte-identical non-latency sections for both engines. | met | nix/mitsume.nix:22-33; eval/baseline/mitsume-v1-nano-x86_64.txt; eval/baseline/own-x86_64-xsmall-reduced.txt; docs/evaluation.md:150; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |
| The committed comparison report produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory; Mitsume's replay operating point is the one stated in Edge coverage E3. | met | eval/baseline/mitsume-v1-nano-versus.txt; eval/baseline/mitsume-v1-nano-dev-sweep.txt; docs/m006-mitsume.md「Mitsume と zenz の比べ」「Mitsume の打鍵の再生の動作点」 |
| The evaluation command prints risk-coverage curves on the UD GSD replay for the per-segment marginal confidence, the top-1/top-2 score gap and today's margin, and the committed report states which separates correct from wrong flushes better. | met | eval/baseline/mitsume-v1-nano-curves.txt:100-133; eval/baseline/own-x86_64-xsmall-curves.txt:98-; crates/eval/tests/cutoff_marginal.rs:36,92; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry, commit 2d3e4ae); docs/m006-mitsume.md「切りはなしの確信度の曲線」 |
| The evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for `hold` = 1, 2 and 3 on the current engine at the shipped thresholds (2.7 / 1.39), and the committed report states how much the fixed rule drives flushing. | met | eval/baseline/own-x86_64-xsmall-hold-sweep.txt; docs/m006-mitsume.md「決まった規則がどれだけ流れ方を決めているか」 |
| The committed outcome report states for each metric whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall (rule in Edge coverage E4), states the source of every number (measured by the command, or author-published), and names the evidence the M008 NEEDS-USER ruling needs (engine latency, memory, determinism, marginal exposure). | met | docs/m006-mitsume.md「結果」「作者の公表値」「M008 に要る証拠」; eval/baseline/mitsume-v1-nano-versus.txt |
| In the fcitx5 IME installed from the Nix package, typing with the default configuration behaves as before and the D-Bus harness passes; the installed package and the addon link no mitsume or ggml library or symbol (absence check in Edge coverage E9), and workspace tests, the Nix output, privacy and provenance checks pass. | met | crates/fcitx5/tests/run-dbus-harness.sh; scripts/check-ime-free.sh; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry) |
| `nix flake show` lists no aarch64-linux output and no `eval-aarch64` package or app, no tracked aarch64 baseline file remains, and README.md and docs/ name no aarch64 or qemu command (absence check in Edge coverage E10). | met | flake.nix; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- review/wave-3.cycle1.md
- tasks/T001-mitsume-pin-build-probe.md
- tasks/T002-hold-sweep.md
- tasks/T003-engine-mitsume-skeleton.md
- tasks/T004-remove-aarch64-baselines-docs.md
- tasks/T005-cutoff-confidence-curves.md
- tasks/T006-versus-latency-outcome.md

## Notes

- none
