# Archive — 008-mitsume-conversion

Milestone: mitsume-conversion
Shipped: 2026-12-17
Final verdict: all criteria met; project verify passed
Waves: 5  Tasks: 13 done / 13 total  Review cycles used: 1/1/1/1/1
Carried forward: 2 DOCS-AUDIT ruling(s)

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| The evaluation command's comparison on the same machine shows Mitsume as default with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher than the previous default and the recorded baseline, with hold rate, keystrokes until flush, Mozc regression accuracy and resident memory reported. | met | eval/baseline/m008-default-check.txt; eval/baseline/m008-previous.txt:3-12,125-129; eval/baseline/m008-mitsume.txt:3-15,129-133; eval/baseline/x86_64-xsmall.txt:4-11; docs/m008-mitsume.md:154-188; .project/tasks/T009-e1-back-to-back-default-check.md:76-77; .project/review/final-gap-1.md |
| The evaluation command reports the conversion-context judgment's accuracy on the context-bearing evaluation items not lower than the previous default's, and lists every sweet-engine lattice extra and dropped table as carried by Mitsume or dropped with its measured effect. | met | eval/baseline/m008-default-check.txt; eval/baseline/m008-mitsume.txt:68,103-110; docs/m008-mitsume.md:190-218; crates/eval/src/slices.rs:8-10; docs/evaluation.md:651; .project/review/wave-4.cycle1.md:48 |
| In the fcitx5 IME installed from the Nix package, typing with the default configuration converts through Mitsume, and the D-Bus harness passes. | met | crates/fcitx5/tests/run-dbus-harness.sh; crates/fcitx5/tests/dbus_harness.py; docs/m008-mitsume.md:9,56,96-152; crates/mitsume/src/ime.rs:153-160; crates/mitsume/src/lib.rs:140-175; crates/fcitx5/src/lib.rs:23; INTENT.md N2, N5, E5, E6, C11; .project/build/verify-ledger.jsonl (772fef4) |
| The installed package carries the Mitsume, Mozc, SudachiDict, Unicode and (when shipped) ggml notices and an `english.dat` whose documented rebuild command from the SCOWL list reproduces it byte for byte; the provenance, Nix output and privacy checks pass. | met | scripts/check-nix-output.sh; scripts/check-inference-libs.sh; scripts/check-provenance.sh; scripts/check-privacy.sh; README.md:45,194-198; docs/m008-mitsume.md:88-94; nix/mitsume.nix; .project/review/final-gap-1.md |
| No fluentim crate imports sweet-engine's converter or dictionary types, no `sweet-dictc` crate or Nix dictc step remains, and no fluentim crate reads any of the sweet-authored tables or the two `eval/*.tsv` files. | met | crates/fcitx5/src/lib.rs:55; crates/fcitx5/Cargo.toml:12; crates/mitsume/Cargo.toml; crates/mitsume/src/lib.rs:11,140-235; crates/rule/src/judge.rs; INTENT.md E8, N7; .project/review/final-gap-1.md |
| The re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly. | met | eval/baseline/m008-mitsume-dev-sweep.txt:1-2,224; crates/fcitx5/src/config.rs:48,55; crates/fcitx5/tests/config_txt.rs; docs/m008-mitsume.md:70-86; .project/build/verify-ledger.jsonl (772fef4); .project/review/final-gap-1.md; .project/review/final-gap-2.md |
| The IME's run-time path links no external inference library other than the pinned mitsume-engine (with its ggml) permitted by the 2026-12-16 charter correction. | met | scripts/check-inference-libs.sh:1-30; Cargo.lock:105-118; crates/mitsume/Cargo.toml; .cargo/config.toml; nix/mitsume.nix; INTENT.md E10, N9; .project/review/final-gap-1.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- plan/build-recovery-308f5d634eb4fdf5194d7dab630cbd27bb7d366f/review/wave-1.cycle1.md
- plan/build-recovery-5fd3a6825cdb96e9536a8ae3340ff90e010caee0/review/wave-1.cycle1.md
- plan/build-recovery-5fd3a6825cdb96e9536a8ae3340ff90e010caee0/review/wave-2.cycle1.md
- plan/build-recovery-5fd3a6825cdb96e9536a8ae3340ff90e010caee0/review/wave-3.cycle1.md
- plan/build-recovery-5fd3a6825cdb96e9536a8ae3340ff90e010caee0/review/wave-4.cycle1.md
- plan/build-recovery-bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a/review/wave-1.cycle1.md
- plan/build-recovery-bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a/review/wave-2.cycle1.md
- plan/build-recovery-bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a/review/wave-3.cycle1.md
- plan/build-recovery-f051f5f5c9753bbb5010209744f57c2f691c3f7d/review/wave-1.cycle1.md
- research/DOCS-AUDIT.md
- research/RESEARCH.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- research/evidence-stack.md
- review/FINAL.md
- review/final-gap-1.md
- review/final-gap-2.md
- review/final-gap-3.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- review/wave-3.cycle1.md
- review/wave-4.cycle1.md
- review/wave-5.cycle1.md
- tasks/T001-mitsume-crate-spikes.md
- tasks/T002-english-dat-nix.md
- tasks/T003-embed-mitsume-addon.md
- tasks/T004-judge-seam-move.md
- tasks/T005-ime-judge.md
- tasks/T006-eval-adapter-slices-ablation-sweep.md
- tasks/T007-unknown-word.md
- tasks/T008-threshold-sweep.md
- tasks/T009-e1-back-to-back-default-check.md
- tasks/T010-default-flip.md
- tasks/T011-eval-zenz-removal.md
- tasks/T012-ime-nix-deletion.md
- tasks/T013-english-tail-decided-boundary.md

## Notes

- none
