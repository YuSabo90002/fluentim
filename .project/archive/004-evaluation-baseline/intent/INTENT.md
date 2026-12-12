# Intent — fluentim own engine: evaluation-baseline

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: evaluation command

## Summary

First milestone of the 脱 sweet-ime program (CHARTER.md, ROADMAP.md entry M001 evaluation-baseline). One documented offline Nix command replays pinned public corpora through `InputMachine` and the current engine's `Judge` exactly as the IME does and prints a deterministic report; the baseline measured on the current, untouched engine is committed so every later replacement can be compared with numbers.

## Problem

The judge's thresholds (3.0 / 1.39) were measured on xsmall with sweet-zenz v0.8.6 numerics, and neither the data nor the method is in the repository; nothing records judgment latency. Without a reproducible evaluation no replacement can be shown "not worse", which the charter requires before every switch.

## Users

The repository owner, deciding each replacement step from the report.

## Success criteria

1. The evaluation command, run offline from the repository with networking disabled, prints a report whose header names machine, ISA, CPU feature path, model and commit, and whose body shows wrong-commit rate, hold rate, keystrokes until flush, AJIMEE accuracy, Mozc regression accuracy and score-distribution summaries, with a separate measured section holding latency p50/p95 and peak resident memory; a second run prints byte-identical sections other than that measured section.
2. The evaluation command's report states how many UD GSD sentences were excluded by the reading-rebuild check, every replayed keystroke line round-trips through the composer, and a committed hand-checked sample of rebuilt readings records its agreement rate.
3. The committed baseline holds the x86_64 xsmall quality and latency numbers, the small-model numbers labelled uncalibrated, and the aarch64 quality numbers from qemu emulation, each produced by the evaluation command on the unchanged current engine; rerunning the command on the same machine reproduces the committed numbers outside the measured section exactly.
4. Evaluation data JSON is read only inside the evaluation crate, no `*.jsonl` is tracked, any tracked `*.tsv` is allow-listed, and `scripts/check-privacy.sh` passes in its strict mode against a tree that tracks `.project/`.
5. The daily IME is unchanged and usable: workspace tests, the D-Bus harness, the Nix output check, and the privacy and provenance checks pass.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | precision | held-out | Every non-latency number is printed with a fixed number of decimal places (rates as percentages with 2 decimals, distribution summaries with 3) and computed in a fixed iteration order, so two runs are byte-identical; pinned by a test that runs the report twice on a small fixed subset and compares the bytes |
| E2 | SC1 | ordering | criterion SC1 | Train/dev/test splits and every corpus iteration use a fixed seed and the corpus's own order; the report header names the seed |
| E3 | SC1 | concurrency | criterion SC1 | Quality sections judge synchronously at every keystroke on one thread (no worker timing); latency is measured in a separate pinned-thread pass, and latency and peak resident memory are printed in the measured section, the only section that may differ between runs |
| E4 | SC2 | empty | criterion SC2 | A UD GSD sentence whose reading cannot be rebuilt (missing or non-kana reading, a character the composer cannot type) is excluded and counted, never replayed partially |
| E5 | SC2 | encoding | held-out | Kana are normalised to the hiragana the user would type (katakana → hiragana, long-vowel ー kept, half-width forms widened) before romaji generation; ん before a vowel or y is typed as `nn`, っ as a doubled consonant; every generated line must round-trip through the composer to the same reading. Pinned by a generator test over these cases |
| E6 | SC3 | boundary | criterion SC3 | The aarch64 qemu baseline may use a reduced corpus subset if the full replay is too slow; the subset is fixed (named, seeded) and the same subset is also reported on x86_64 for direct comparison |
| E7 | SC3 | idempotency | criterion SC3 | Rerunning on the same machine reproduces the committed numbers outside the measured section exactly; latency and memory numbers are recorded with their pass count and thread pinning and are not required to match |
| E8 | SC4 | none | dismissed | Repository-content checks with a fixed search space (`git ls-files`, the existing privacy script) |
| E9 | SC5 | none | dismissed | Existing checks with pass/fail results; the engine and IME are unchanged |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | fetch or send anything over the network at run time | criterion SC1 | Data come only from Nix fixed-output fetches (commit + sha256); the command runs with networking disabled |
| N2 | SC4 | use the user's input log, any user typing, or track keystroke/log data in the repository | criterion SC4 | Only pinned public corpora; no tracked `*.jsonl`; strict privacy check passes |
| N3 | SC3 | change or tune the engine while measuring the baseline | criterion SC3 | The baseline is produced on the unchanged current engine; no sweet-engine, sweet-zenz, judge or frontend change in this milestone |
| N4 | SC1 | drop or misstate the licences and attribution of the evaluation data | judgment | The reviewer checks the docs name UD Japanese GSD (CC BY-SA 4.0), AJIMEE-Bench (CC BY-SA 3.0), Mozc regression TSVs (BSD-3) and the ITA corpus (Unlicense) with their sources, and that any vendored file carries its notice |
| N5 | SC2 | none | dismissed | Reading rebuild affects only measurement quality, covered by SC2's counts and agreement rate |
| N6 | SC5 | none | dismissed | Unchanged daily IME; covered by existing checks |

## Scope: in

- A fluentim-owned evaluation crate that judges synchronously at every keystroke with the IME's request shape (`detect: false`, `cut: Some(reading.len())`), superseding the role of `sweet-cli eval`/`eval-ajimee`/`bench`
- Nix fixed-output fetches (commit plus sha256) of UD Japanese GSD, AJIMEE-Bench `evaluation_items.json`, Mozc `quality_regression_test` TSVs and the ITA corpus; nothing fetched at run time
- UD GSD typed-reading rebuild from UniDic fields with excluded sentences counted, bunsetsu ground truth, seeded train/dev/test splits
- A fluentim-authored kana-to-romaji keystroke generator, every line round-trip-checked against the composer in use
- Metrics: wrong-commit rate, hold rate, keystrokes until flush, AJIMEE exact match and MinCER, Mozc regression accuracy, per-segment margin and homophone-gap distributions, resident memory; judgment latency p50/p95 in a separate pinned-thread pass
- Baseline of the current engine (main 2562180 lineage) labelled with machine, ISA, CPU feature path, model and commit: x86_64 (AVX2+FMA) quality and latency for xsmall, small labelled uncalibrated, and an aarch64 quality baseline under Nix qemu-aarch64 emulation; committed to the repository
- Documentation of the command and of the data licences and attribution (UD GSD CC BY-SA 4.0, AJIMEE-Bench CC BY-SA 3.0, Mozc BSD-3, ITA Unlicense)

## Scope: out (vetoes)

- Any behaviour change to sweet-engine, sweet-zenz, the judge or the frontend — the baseline measures the engine as shipped (ROADMAP M001)
- Deleting `sweet-cli` — it depends on `ZenzReranker` and goes with sweet-zenz in M002 (ROADMAP M001)
- aarch64 latency — measured on x86_64 only ("Nix の qemu で確かめる（推奨）")
- The user's input log, network services, the zenz-v2.5 dataset or any tracked `*.jsonl` as evaluation data (charter veto)
- Carried from CHARTER.md: GPU or external inference libraries (candle included: "入れる。使わない（推奨）"); network access, learning, user dictionaries, file writes outside the input log writer, own windows

## Constraints

- Inherited from CHARTER.md: Linux/fcitx5, Rust workspace plus C++ addon, Nix flake only; x86_64-linux and aarch64-linux, CPU only; every milestone daily-usable; replacements switched only when not worse and not slower; third-party data keep their licences and attribution.
- SYNTHESIS.md decisions bind: evaluation corpus set, AJIMEE pinning, evaluation harness and baseline recording, cross-ISA scope (baseline per ISA), aarch64 via Nix qemu.
- New evaluation code is fluentim-authored (no copying from sweet-ime or sweet-cli), per charter success criterion 1.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`.

## Current state (brownfield only)

- **What exists**: fluentim 0.1.0 at main 2562180: `InputMachine` (crates/input) drives a `Judge` (crates/rule `Engine`) that scores sweet-engine converter candidates with sweet-zenz (`Zenz::score`, xsmall default); the fcitx5 worker swaps judges through `Box<dyn Judge + Send>`. `sweet-cli eval`/`eval-ajimee` measure upstream's rerank pipeline, not fluentim's judgment; nothing reads `Response.elapsed`. Workspace tests 326 passed / 4 ignored; D-Bus harness 217 ok.
- **Must not break**: the daily IME behaviour, privacy invariants, all existing checks.
- **Doc-vs-code rulings**: none new (audit queue empty; README "対象の経路" stays accept-drift).
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- The UD GSD reading-rebuild rules are untested; a low agreement rate would weaken every later replay number (wave-1 blocker per SYNTHESIS.md)
- Latency numbers are noisy on a desktop machine; p95 comparisons need a pinned thread count and repeated passes to be meaningful
- Running the replay under qemu-aarch64 emulation may be slow enough to need a reduced but fixed corpus subset for the aarch64 baseline
- LESSONS.md: a privacy check run in a narrowed scope once missed a tracked `.project` file; touching `scripts/check-privacy.sh` (tsv allowlist) needs the strict check in Verify

## Open questions

- none

## Corrections
- C1 2026-12-11: "待ち時間の節へ移す" — resident memory is not reproducible to the MiB between runs (even single-threaded, mapped dictionary/model pages vary with the OS page cache), so it moves out of the byte-identical sections into the measured section with latency (SC1, SC3, E3, E7 revised).
