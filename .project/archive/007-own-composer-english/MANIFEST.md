# Archive — 007-own-composer-english

Milestone: own-composer-english
Shipped: 2026-12-16
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 4 done / 4 total  Review cycles used: 1/1
Carried forward: 2 DOCS-AUDIT ruling(s)

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora, and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table. | met | eval/baseline/composer-equality.txt:1-16, :1278-1366, :1367-1447; docs/evaluation.md:503-525; .project/tasks/T002-equality-report.md Log; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |
| The evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped tables with wrong-commit rate at most 0.10 percentage points higher and AJIMEE accuracy not lower, and judgment latency p95, measured back to back with the previous composer on the same quiet host, at most 5% higher. | met | eval/baseline/own-x86_64-xsmall-m007-check.txt; eval/baseline/own-x86_64-xsmall-m007-old.txt; eval/baseline/own-x86_64-xsmall-m007.txt; docs/evaluation.md:546-600; .project/tasks/T004-composer-check-latency.md Log; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |
| In the fcitx5 IME, typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), except the spellings listed in the committed equality report as coming only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` (for example `GitHub` + Space now commits `ぎてゅb `), and `fluentim-input` and `fluentim-eval` contain no `sweet_engine` import. | met | /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (entry for c0e61080ed8eae533c38566dbc368aad9809bbfe, exit 0); eval/baseline/composer-equality.txt:1278-1447; docs/evaluation.md:527-544; crates/fcitx5/tests/dbus_harness.py |
| The SCOWL notice stays installed, and workspace tests, the Nix output, privacy and provenance checks pass. | met | assets/licenses/english-words.txt:1-12; README.md:175-177; crates/engine/src/english.rs:19; crates/engine/build.rs:23-24; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- plan/build-recovery-7d71b107181e8b26b484013b906c6041e9702a92/review/wave-1.cycle1.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-own-kana-words-scowl.md
- tasks/T002-equality-report.md
- tasks/T003-switch-remove-sweet-imports.md
- tasks/T004-composer-check-latency.md

## Notes

- none
