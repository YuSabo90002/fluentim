# Archive — 010-marginal-cutoff

Milestone: marginal-cutoff
Shipped: 2026-12-18
Final verdict: all criteria met; project verify passed
Waves: 3  Tasks: 3 done / 3 total  Review cycles used: 1/1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The evaluation command, run on the UD GSD test split with the default converter (Mitsume through the IME adapter), prints risk-coverage curves (wrong-commit rate versus hold rate) of the calibrated marginal judgment (fused marginals) and of the margin judgment (today's default gap rule), plus the uncalibrated `attn_marginal` curve alongside, and prints one line stating which judgment is better under the M006 comparison rule W(H) (minimum wrong-commit rate among points with hold rate ≤ H) at the margin default's test hold rate; the marginal statistic's source (`fused` or the recorded `attn` fallback) and its unmatched-segment count are printed. | met | eval/calibration/m010-marginal-curves.txt:15,106,156-162; .project/review/wave-2.cycle1.md (T002/AC6); .git/gsd-path/dispatch/gsd-path-M010/T002/manual-2026-12-17T180112+0000/verify.json (ime_curves tests `w_of_h_and_ties_go_to_margin`, `calibration_requirements`, `curves_section_lines` ok); project Verify grep `^better: (marginal\|margin) ` passed (.project/build/verify-ledger.jsonl, commit 6940c69) |
| The evaluation command's `--default-check` on the same machine (previous = the margin default report, baseline = `eval/baseline/x86_64-xsmall.txt`, report = the default after M010) prints wrong-commit rate not higher, AJIMEE exact match not lower and judgment p95 not higher, with hold rate and keystrokes until flush reported, and ends `verdict: pass`. When `--compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical` (converter output unchanged, result hash unchanged), the committed `eval/baseline/m008-mitsume.txt` is the previous report; a new latency measurement happens only for a changed default and only on a quiet host after explicit owner confirmation. When the margin judgment stays default, the file-only `--default-check` reproduces `eval/baseline/m008-default-check.txt` byte for byte. | met | eval/baseline/m008-default-check.txt; crates/fcitx5/src/config.rs:69; .project/review/final-gap-1.md; .project/build/verify-ledger.jsonl (last entry, commit 6940c69); .project/tasks/T003-*.md Log; .git/gsd-path/dispatch/gsd-path-M010/T003/manual-2026-12-17T192733+0000/verify.json |
| The calibration data selection (the seed and the 1000 chosen typable UD GSD train lines, reproducibly derived), the calibration command, the fitted parameters per depth (0, 1, 2, ≥3), the chosen ρ_d with the dev selection line, and the calibration curve are committed as new files; rerunning the documented calibration command reproduces the committed parameter file byte for byte (charter SC4). The rerun is done once, as the calibration task's authoritative isolated Verify; the project Verify cites that recorded result and does not rerun it. | met | eval/calibration/m010-marginal-params.txt:1,4,1241; .git/gsd-path/dispatch/gsd-path-M010/T002/manual-2026-12-17T180112+0000/verify.json; .project/review/wave-2.cycle1.md (T002/AC1, AC3, AC4, AC5); docs/evaluation.md (calibration command) |
| In the fcitx5 IME with the default configuration, the default cut-off judgment decides flushes; when the marginal judgment is default it flushes by ρ_d without the fixed `hold` rule. `judgment = margin` and `judgment = marginal` in `config.txt` select either judgment, the settings summary line shows `judgment`, an existing `config.txt` carrying `threshold_nats` or `hold` keeps loading without a new warning, and the D-Bus harness passes with both values. | met | .project/build/verify-ledger.jsonl (last entry, commit 6940c69, harness stdout); crates/fcitx5/src/config.rs:69; crates/fcitx5/tests/config_txt.rs:63,174-176,229,478; .git/gsd-path/dispatch/gsd-path-M010/T003/manual-2026-12-17T192733+0000/verify.json (harness scene 33); .project/review/wave-3.cycle1.md |
| `docs/` records the outcome of the marginal-judgment measurement (curves, dev selection, test comparison, default decision); when the outcome is negative, the record says that the margin judgment stays default, and the IME default is unchanged. | met | docs/m010-marginal.md:105; crates/fcitx5/src/config.rs:69; .project/review/wave-3.cycle1.md (T003/AC6); .project/build/verify-ledger.jsonl (last entry, commit 6940c69) |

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
- tasks/T001-marginal-statistic-rule.md
- tasks/T002-calibration-curves.md
- tasks/T003-judgment-key-default.md

## Notes

- none
