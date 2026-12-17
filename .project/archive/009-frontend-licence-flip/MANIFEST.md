# Archive — 009-frontend-licence-flip

Milestone: frontend-licence-flip
Shipped: 2026-12-17
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 2 done / 2 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| Search space: the repository tree at HEAD minus the charter's exclusions plus the 2026-12-17 correction (`':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline'`). Checks: `git grep -n -i -E 'sweet[-_ ]?(ime\|engine\|zenz\|dictc\|cli\|fcitx5)\|\bsweet_\|SWEET_' -- . <exclusions>` and `git grep -n -E '\bSweet[A-Z]\|Converter::Sweet\|SWEET' -- . <exclusions>` print only lines inside README.md's history section (the `### sweet-ime` subsection under `## 出典とライセンス`, up to the next heading), and that section keeps the upstream MIT notice (`Copyright (c) 2026 Sweet IME contributors`); `crates/engine` does not exist; no Cargo workspace member, package name or Nix flake attribute contains `sweet`; the committed reports under `eval/baseline/` are byte-unchanged from M008. Absent = all of these hold. | met | README.md:167-179; Cargo.toml `[workspace]`; .project/build/verify-ledger.jsonl last entry (commit d14c39e, result pass); .project/review/final-gap-1.md |
| The evaluation command built at HEAD reproduces M008's default byte for byte apart from latency: `--compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical` and the committed dev sweep command reproduces `eval/baseline/m008-mitsume-dev-sweep.txt` byte for byte; and the file-only `--default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` output equals `eval/baseline/m008-default-check.txt` and ends `verdict: pass` (wrong-commit not higher, AJIMEE not lower, judgment p95 not higher than the recorded baseline; p95 from M008's quiet-host T009 measurement, not re-measured). | met | eval/baseline/m008-default-check.txt; .project/build/verify-ledger.jsonl last entry (d14c39e, pass, exit 0); .project/review/wave-1.cycle1.md (T001/AC5); docs/evaluation.md:787 |
| In the fcitx5 IME installed from the renamed Nix package, the addon `fluentim` loads, converts through Mitsume and commits; the D-Bus harness passes with `FLUENTIM_TEST_DBUS_CONFIG` (the old `SWEET_TEST_DBUS_CONFIG` no longer exists); and `config.txt` and the input log are read and written at exactly the same paths as in M008 (`$XDG_CONFIG_HOME/fluentim/config.txt`, default `~/.config/fluentim/config.txt`; the input log under `$XDG_STATE_HOME/fluentim`), checked by a test. | met | .project/build/verify-ledger.jsonl last entry (d14c39e, pass, exit 0); crates/paths/tests/per_user_paths.rs; crates/paths/src/lib.rs:15-24; crates/fcitx5/cpp/fluentim.h; crates/fcitx5/src/ffi.rs; crates/fcitx5/tests/dbus_harness.py |
| The installed package contains no `licenses/sweet-ime.txt` and keeps every other notice M008 ships (`mitsume-engine.txt`, `mitsume-v1-nano.txt`, `mitsume-single-kanji.txt`, `mitsume-signs.txt`, `ggml.txt`, `dictionary-oss.txt`, `sudachidict.txt`, `english-words.txt`); LICENSE is MIT with `Copyright (c) 2026 YuSabo90002` and no sweet-ime notice; the rewritten `scripts/check-provenance.sh`, `scripts/check-nix-output.sh` and strict `scripts/check-privacy.sh` pass. | met | LICENSE; README.md:167-179; scripts/check-privacy.sh; scripts/tests/check-privacy-test.sh; scripts/check-provenance.sh; scripts/check-nix-output.sh; .project/build/verify-ledger.jsonl last entry (d14c39e, pass); .project/review/wave-2.cycle1.md |
| The flake builds `.#fluentim` and `.#eval` for x86_64-linux with CPU only, and `scripts/check-inference-libs.sh` passes on the installed package (no external inference library other than the pinned mitsume-engine with its ggml, charter correction 2026-12-16). | met | scripts/check-inference-libs.sh; nix/mitsume.nix:76; .project/build/verify-ledger.jsonl last entry (d14c39e, pass, exit 0) |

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
- tasks/T001-renamed-frontend-paths-engine-deletion.md
- tasks/T002-licence-notices-provenance-docs.md

## Notes

- none
