# Intent — fluentim M006 prefix-cutoff (Mitsume measurement and cut-off core)

<!-- Written by /gsd-path-define. Every downstream agent reads this first.
     Constraints and vetoes here override everything downstream. -->

Lane: milestone   <!-- derived from ROADMAP.md M006 (re-slice approved 2026-12-15, checkpoint 42e33f0); the entry lists no open questions, so research and decide are skipped -->

Review panel: off

Finding skeptics: off

Surfaces: evaluation command, fcitx5 IME

## Summary

The evaluation command measures the pinned mitsume-v1-nano against zenz-v3.1-xsmall under identical conditions, prototypes a per-segment cut-off confidence from Mitsume's marginals against today's margin, and sweeps the fixed `hold` rule, with the outcome committed as a report, while the IME stays unchanged and the aarch64 target is removed. The slug `prefix-cutoff` is historical; this milestone is the core of the cut-off judgment on Mitsume (owner memo `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md`, 方針 "変換は Mitsume に任せ、fluentim は確定の判断に集中する"). Its report is the evidence for the M008 ruling on how Mitsume runs in the IME.

## Problem

fluentim's conversion quality is bounded by zenz-v3.1-xsmall (AJIMEE 73.37%, p95 60.46 ms on the own runtime), while Mitsume publishes 90% AJIMEE at 9.95M parameters (author's numbers; 76.43% on AJIMEE v2). Nobody has measured Mitsume on fluentim's typing replay (wrong-commit rate, hold rate, keystrokes until flush), and the cut-off judgment is driven mostly by the fixed `hold = 3` rule rather than by a probability (threshold sweep 3.0→2.5 moved hold rate only 73.44%→71.31%). The owner needs measured numbers before deciding whether Mitsume replaces the converter (M008) and how it runs in the IME.

## Users

The owner (single developer and daily user of fluentim on x86_64-linux fcitx5), reading the evaluation command's report to make the M008 ruling. The IME's daily users see no change in this milestone.

## Success criteria

1. The evaluation command, run offline from the repository with networking disabled, builds the pinned mitsume-engine and loads the pinned mitsume-v1-nano files whose hashes match the Nix pins, and a second run on the same machine with the same arguments (Mitsume's quality pass at 1 thread) prints byte-identical non-latency sections for both engines.
2. The committed comparison report produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory; Mitsume's replay operating point is the one stated in Edge coverage E3.
3. The evaluation command prints risk-coverage curves on the UD GSD replay for the per-segment marginal confidence, the top-1/top-2 score gap and today's margin, and the committed report states which separates correct from wrong flushes better.
4. The evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for `hold` = 1, 2 and 3 on the current engine at the shipped thresholds (2.7 / 1.39), and the committed report states how much the fixed rule drives flushing.
5. The committed outcome report states for each metric whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall (rule in Edge coverage E4), states the source of every number (measured by the command, or author-published), and names the evidence the M008 NEEDS-USER ruling needs (engine latency, memory, determinism, marginal exposure).
6. In the fcitx5 IME installed from the Nix package, typing with the default configuration behaves as before and the D-Bus harness passes; the installed package and the addon link no mitsume or ggml library or symbol (absence check in Edge coverage E9), and workspace tests, the Nix output, privacy and provenance checks pass.
7. `nix flake show` lists no aarch64-linux output and no `eval-aarch64` package or app, no tracked aarch64 baseline file remains, and README.md and docs/ name no aarch64 or qemu command (absence check in Edge coverage E10).

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | idempotency | criterion SC1 | Owner ruling "品質の回は 1 スレッドに固定 (推奨)": Mitsume's quality pass runs at 1 thread so the repeat run is byte-identical; latency is a separate pass at the same thread count as zenz; latency and RSS stay in measured sections exempt from repeat identity (LESSONS 004) |
| E2 | SC1 | concurrency | criterion SC1 | Offline: all Mitsume engine, weights and data files come from Nix fixed-output fetches; the evaluation command opens no network connection |
| E3 | SC2 | boundary | criterion SC2 | Owner ruling "保留率をそろえて誤確定を比べる (推奨)". Mitsume replay operating point: candidates and segmentation from Mitsume, judged by its top-1/top-2 segment score gap with `hold = 3`; the gap threshold is chosen on the UD GSD dev split to give a hold rate not higher than zenz-v3.1-xsmall's dev hold rate, and numbers are reported on test |
| E4 | SC5 | precision | criterion SC5 | Owner ruling "許容幅 0、数字をそのまま記録 (推奨)". "Not worse" uses zero tolerance on the reported values (percentages at two decimals, keystrokes at three, latency in ms at two); this milestone switches nothing, so the verdict only informs M008 |
| E5 | SC3 | empty | held-out | A segment whose marginal cannot be matched to an edge of the candidate path (no edge with the same start, end and surface) gets confidence 0 (always held) and is counted; the count is printed with the curve |
| E6 | SC3 | encoding | held-out | Segment start/end are matched in Unicode scalar values (Rust `char` indices) of the reading, not bytes |
| E7 | SC4 | boundary | criterion SC4 | Exactly `hold` = 1, 2 and 3, at thresholds 2.7 / 1.39, on the UD GSD test split, current engine (zenz-v3.1-xsmall, own runtime int8) |
| E8 | SC2 | empty | dismissed | Every corpus is pinned and non-empty; the existing evaluation already refuses missing data |
| E9 | SC6 | empty | criterion SC6 | Absence check: search space = store paths of the `nix build .#fluentim` closure (`nix-store -qR`), `cargo tree` of the IME crate (`sweet-fcitx5`, normal deps) and dynamic/static symbols of the installed `fluentim.so` (`nm -D`, `nm`); check = case-insensitive grep for `mitsume` and `ggml`; absent = zero matches in all three |
| E10 | SC7 | empty | criterion SC7 | Absence check: search space = `nix flake show` output, `git ls-files eval/baseline`, `README.md` and `docs/`; check = grep -i for `aarch64` and `qemu`; absent = zero matches (the runtime's NEON kernel source may stay, outside this search space) |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | fetch anything from the network at evaluation run time or use the user's input log as data | criterion SC1 | Charter privacy veto; offline run with networking disabled; privacy check in SC6 |
| N2 | SC6 | ship Mitsume or ggml into the IME, the C ABI or the installed package | criterion SC6 | 2026-12-15 correction: evaluation-only exception |
| N3 | SC5 | present author-published numbers as fluentim measurements, or omit a metric where Mitsume is worse | judgment | The reviewer checks that every number's source is labelled and every SC2 metric appears with its verdict, including unfavourable ones |
| N4 | SC2 | none | dismissed | Measurement output read only by the owner; no person-facing behaviour beyond N1 and N3 |
| N5 | SC3 | none | dismissed | Prototype curves in the evaluation output only; no person-facing behaviour |
| N6 | SC4 | none | dismissed | Sweep of the current engine in the evaluation only; the IME's `hold` is unchanged |
| N7 | SC7 | none | dismissed | Build-target removal; affects no person (owner ruled aarch64 unused) |

## Scope: in

- Pinning mitsume-engine (commit plus hash, with its ggml) and the mitsume-v1-nano weights (plus the lexicon and data files the engine needs) through Nix fixed-output fetches, built and run only inside the evaluation crate/command (2026-12-15 veto exception "評価だけ先に許可 (推奨)"); nothing in the IME, the C ABI or any installed run-time path
- Evaluating mitsume-v1-nano against zenz-v3.1-xsmall (the current default) under identical conditions on the same machine: AJIMEE-Bench, the Mozc regression TSVs, the UD GSD typing replay (wrong-commit rate, hold rate, keystrokes until flush), judgment latency p50/p95 and resident memory, in the existing report layout
- A prototype per-segment confidence built from Mitsume's per-edge marginals (`attn_marginal` matched to the candidate path's segment start, end and surface) and from the top-1/top-2 segment-candidate score gap, compared with today's margin on the UD GSD replay as risk-coverage (wrong-commit versus hold) curves
- A `hold` sweep of 1, 2 and 3 on the current engine and thresholds
- Removing the aarch64 target from the build and checks (charter correction 2026-12-12): the flake's aarch64-linux system and `eval-aarch64` package/app, the qemu cross-evaluation and its baseline files, and docs that name them (the runtime's NEON kernel source may stay as unbuilt code)
- Evaluation-only attribution for the pinned Mitsume parts (mitsume-engine and weights Apache-2.0, embedded Mozc BSD-3-Clause and Unicode License v3 tables, ggml MIT) documented with the evaluation command
- A committed report stating the outcome of each measurement

## Scope: out (vetoes)

- Any default switch: the IME's converter, scorer, thresholds and `hold` stay as shipped in M005 — "既定の切り替えはしません"
- Mitsume or ggml in the IME, the C ABI or the installed package — "評価だけ先に許可 (推奨)"; how Mitsume runs in the IME is decided after this measurement (M008)
- Rebuilding `english.dat` from SCOWL and installed Mitsume licence notices (M008)
- The calibrated cut-off judgment with depth thresholds and its switch-in (M010)
- The own romaji composer and English word classes (M007)
- Training a model or head (separate model repository, charter correction 2026-12-13)
- GPU inference; network access; the user's input log as data (charter vetoes)
- Do not break: the IME's current typing, preedit, candidate and commit behaviour (D-Bus harness), the shipped evaluation reports' comparability (`--compare`/`--against` on existing baselines for the zenz path)

## Constraints

- Linux x86_64 only, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake, CPU only (charter, as corrected 2026-12-12)
- External inference libraries stay vetoed except the pinned mitsume-engine with ggml inside the evaluation crate/command (charter correction 2026-12-15)
- Third-party data keep their licences and attribution; Mitsume parts are pinned by commit and hash
- Latency (`judgment p50/p95`) is measured only on the owner's quiet host after an explicit owner confirmation (LESSONS 005)
- OS-measured quantities (latency, RSS) live in measured sections exempt from repeat identity (LESSONS 004)
- Workspace tests need `FLUENTIM_TEST_ASSETS` from the Nix build; never `cargo test` without it
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M006

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace (8 members) plus fcitx5 C++ addon via Nix flake; IME = C ABI → `fluentim_input::InputMachine` → `fluentim_rule::Engine` holding a concrete `sweet_engine::Converter` for candidates and the own `fluentim_runtime::Runtime` (int8, AVX2/NEON/scalar, deterministic) for scoring; margins against thresholds 2.7 / 1.39 with `hold = 3` (`crates/rule/src/rule.rs`). `fluentim-eval` replays UD GSD typing, AJIMEE, Mozc TSVs and ITA through the same engine, with `--compare`/`--against` and golden score-dump hashes; flake still builds aarch64-linux and `eval-aarch64` (qemu). No candidate-source seam exists in fluentim-rule.
- **Must not break**: IME behaviour and D-Bus harness; privacy and provenance checks; existing evaluation baselines' reproducibility for the zenz path.
- **Doc-vs-code rulings**: DOCS-AUDIT queue #1, #2 (README.md / docs/evaluation.md "only evaluation file") fix-code, planned no — queued until `eval/everyday.tsv` and `eval/newwords.tsv` are removed (now M008 mitsume-conversion scope); #3, #6 accept-drift; #4, #5 done in M005 (T005). No new conflict.
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- The author-published 90% AJIMEE for mitsume-v1-nano (against 76.43% on AJIMEE v2) is the author's own measurement; fluentim's numbers may differ and the replay's wrong-commit and hold rates are unpublished
- ggml CPU results may vary across runs or thread counts; the determinism criterion relies on a pinned thread count in the Mitsume quality pass
- The per-edge marginals may not be exposed by mitsume-engine's public API (the C API gives the pruner CRF values; the fused marginals are internal), forcing a narrower prototype or a patched pinned build inside the evaluation only
- M005's checks state that `Cargo.lock` has no ggml package; wiring the engine into the evaluation crate must keep the IME build and closure free of it, and any check scoped to the whole lockfile must be re-scoped to the IME
- Mitsume's `english.dat` has no recorded source; the evaluation may need to run without it or with a SCOWL-built copy, which must be stated in the report
- Mitsume's input form (kana reading vs romaji) and segmentation differ from sweet-engine's; the replay adapter must map Mitsume segments to the cut-off boundaries without changing the corpus ground truth

## Open questions

- None

## Corrections

- C1 2026-12-15: "評価だけ先に許可 (推奨) — M006 では mitsume-engine（ggml を含む）を fluentim-eval の中だけで固定版として使って測ります。IME 本体での使い方（そのまま組み込むか、自前のランタイムに移植するか）は結果を見てから決めます。"
- C2 2026-12-15: "M006 を Mitsume に差し替え (推奨) — M006 は次の 3 つを担当します：fluentim-eval で mitsume-v1-nano を zenz-xsmall と同じ条件で測る、文節ごとの周辺確率を試作して margin と比べる、hold を 1/2/3 で変えて測る。既定の切り替えはしません。旧 M006（作曲器・英語）は M007 に移します。"
- C3 2026-12-15: "保留率をそろえて誤確定を比べる (推奨)" (E3)
- C4 2026-12-15: "品質の回は 1 スレッドに固定 (推奨)" (E1)
- C5 2026-12-15: "許容幅 0、数字をそのまま記録 (推奨)" (E4)
- C6 2026-12-15: "承認して計画へ (推奨)" — remaining edge and prohibition rows accepted as proposed; latency measured only after the owner confirms a quiet host
