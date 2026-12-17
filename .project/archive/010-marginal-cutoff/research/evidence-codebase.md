# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-17 (audited HEAD f83a39452e25563cef27906045c810b0e4f30728, verify sidecar at that revision; focus: M010 `marginal-cutoff`)
Checks run: static only, per owner constraint (no cargo build/test, no nix build, no eval or latency run, no D-Bus harness). `git rev-parse HEAD` → f83a394 (clean sidecar); `git ls-files` (1287 tracked); `git log --oneline -25 --no-merges`; `git log --since=2026-12-15 --name-only -- crates` (file churn); read-only grep of the pinned mitsume-engine checkout `~/.cargo/git/checkouts/mitsume-engine-0519bcf3e717755a/2eb5023` (the rev in `crates/mitsume/Cargo.toml`). Nothing under `eval/baseline/` was modified or re-measured; baseline files were only read with grep.

## Map

- **Stack**: Rust 2024 workspace, resolver 3 (`Cargo.toml`), 7 crates: `fluentim-fcitx5` (fcitx5 addon: Rust staticlib + C++ `cpp/engine.cpp`, `CMakeLists.txt`), `fluentim-rule` (judgment seam + commit rule), `fluentim-input` (`InputMachine` composer/state machine), `fluentim-log`, `fluentim-eval` (evaluation CLI `fluentim-eval` + `fluentim-mitsume-probe`), `fluentim-mitsume` (embedded engine wrapper), `fluentim-paths`. Converter: pinned `mitsume-core`/`mitsume-ggml` git rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (`crates/mitsume/Cargo.toml:20-21`), vendored from the Nix store via `.cargo/config.toml` source replacement (`target/nix-mitsume/vendor`); `opt-level = 3` for those two packages in dev profile. Nix flake (`flake.nix`, `nix/package.nix`, `nix/eval.nix`, `nix/eval-data.nix`, `nix/mitsume.nix`) pins eval data: UD Japanese GSD rev `33e7310b…` (`nix/eval-data.nix:13-16`), AJIMEE-Bench, Mozc test TSVs, ITA corpus.
- **Entry points**: fcitx5 addon `lib/fcitx5/fluentim.so` (C ABI in `crates/fcitx5/src/ffi.rs`, `cpp/fluentim.h`); settings file `$XDG_CONFIG_HOME/fluentim/config.txt` parsed by `crates/fcitx5/src/config.rs::parse_config`; evaluation `crates/eval/src/main.rs` → `cli.rs` (flags `--engine --adapter --threshold-nats --strong-nats --hold --typing-split --subset --seed --threads --quality-threads --latency-passes --curves --slices --ablation --sweep --reference --compare --against --versus --default-check --baseline --report …`, `cli.rs:279-389`); D-Bus harness `crates/fcitx5/tests/run-dbus-harness.sh` → `dbus_harness.py` against a private fcitx5.
- **Architecture**: Keystrokes go into `fluentim_input::InputMachine`, which issues a `JudgeTicket`; a `Judge` (IME: `fluentim_mitsume::ImeJudge` on a worker thread, `crates/fcitx5/src/worker.rs`) returns a `Response` of `SegmentView`s (`crates/rule/src/judge.rs`). `InputMachine::apply_judgment` (`crates/input/src/lib.rs:1024-1150`) computes per-segment `met` via `fluentim_rule::hold_reasons` (scalar `margin >= threshold_nats`, homophone, reselected, disagreement, unknown_word, length-bound; `crates/rule/src/rule.rs:123-159`), counts right-context segments with `right_counts(n, Counting::Eng)` (or `stable_counts` when `stable_k > 1`), then flushes the leading run with `flush_count(met, right_done, hold)` (`rule.rs:191-193`). The evaluation replays the same `InputMachine` synchronously per keystroke (`crates/eval/src/replay.rs`, `typing.rs`), so a rule change in `fluentim-rule`/`fluentim-input` reaches both the IME and the replay through one code path.
- **Conventions**: Module-level `//!` docs heavy with INTENT/SC/owner-ruling citations; owner rulings quoted verbatim in Japanese; user-facing warnings in Japanese, code docs in English. `anyhow` errors with `.with_context`; config errors fall back to default with one warning per line (`config.rs:385-417`); value checks centralised in `fluentim_rule::values` (`check_hold` 1..=4, `check_nats` finite ≥ 0). Tests are integration tests per behaviour under `crates/*/tests/*.rs`, named after INTENT ids (e.g. `e5_unmatched_segment_gets_zero_and_is_counted`). Reports are byte-deterministic text sections (`== typing ==`, `== curves ==`, `== latency ==` …) with fixed-point integer formatting (`typing.rs:26-28`); measured reports are saved verbatim under `eval/baseline/` and referenced by filename in `docs/m00N-*.md`. Commits: `T0NN: <Japanese summary>` for tasks, `build:/plan:/ship:/integrate:` for pipeline commits.
- **Maturity**: Mitsume is the only converter since M008 T012 (zenz/sweet paths deleted, `config.rs:21-26`). IME default: `threshold_nats = 1.0`, `strong_nats = 3.0`, `hold = 3`, `stable_k = 1`, all hold conditions on (`config.rs:41-55, 215-230`). Eval default is `--engine mitsume --adapter ime`. ~60 integration test files; latest committed default-check `eval/baseline/m008-default-check.txt` reports `verdict: pass` (Mitsume wrong-commit 2.79 %, hold rate 52.73 %, judgment p95 13.98 ms, keystrokes 16.019; quoted in `docs/m008-mitsume.md:170-184`). Test pass state not re-verified in this inspection (no cargo run).
- **Recent activity**: M009 (frontend-licence-flip) shipped and integrated (`f83a394`, `137259d`): renames to fluentim, `fluentim-paths`, LICENSE flip. Before that M008 (mitsume-conversion, `2e084bd`) swapped the IME to Mitsume and removed zenz. Since 2026-12-15 churn concentrates in `crates/eval/src/lib.rs` (13), `crates/eval/src/cli.rs` (12), `crates/fcitx5/src/config.rs` and `tests/config_txt.rs` (6 each), `dbus_harness.py` (5), `crates/eval/src/cutoff.rs` (4).

## Finding: A per-segment marginal statistic already exists, but only on the non-default M006 adapter

- **Claim**: `fluentim_mitsume::judge::MitsumeConfidence::Marginal` and `match_marginals` map each candidate-0 segment to the `attn_marginal` of the first pruned-DAG edge with equal (start, end, surface), 0.0 and counted as `unmatched` when none matches. It is reachable only through `ConvertJudge` (used by `--curves`) and the M006 `MitsumeJudge`; the IME/default adapter `ImeJudge` always uses `MitsumeConfidence::Gap`.
- **Source**: `crates/mitsume/src/judge.rs:81-91, 193-251, 300-334`; `crates/mitsume/src/ime.rs:22-27` (stretch views via `segment_views_by(..., MitsumeConfidence::Gap)`); `crates/eval/src/cutoff.rs:333-350`; test `crates/eval/tests/cutoff_marginal.rs`.
- **Confidence**: high
- **Why it matters here**: Scope item 1 ("computed by fluentim on the default Mitsume path in both the evaluation and the IME") is new work in `ImeJudge` (fixed spans, spellings, length bound, homophone-gap extra conversion, piece offsets), not a flag flip. The M006 prototype is the reusable starting point for the statistic itself.

## Finding: The M006 prototype marginal measured worse than the gap

- **Claim**: On UD GSD test (`full`, 328 lines, M006 adapter, hold 3) the uncalibrated `marginal` curve had higher wrong-commit than `gap` at every compared hold rate (70 %: 2.84 % vs 1.85 %; 72.62 %: 2.72 % vs 1.81 %; 80 %: 2.53 % vs 1.67 %; 90 %: 1.47 % vs 1.14 %); `marginal 1.0` jumps to 20.00 % wrong; `unmatched` was 0 at every point (e.g. `0/112306`). The doc concludes the marginal is not shown to be a better commit confidence than the gap.
- **Source**: `docs/m006-mitsume.md` § 切りはなしの確信度の曲線 (tables and 結論), citing `eval/baseline/mitsume-v1-nano-curves.txt`.
- **Confidence**: high (numbers copied from the committed doc; baseline not re-run)
- **Why it matters here**: The roadmap's first risk is already partly realised for the single-threshold, `attn_marginal`-only form. M010's case rests on per-depth calibration and/or a different marginal source; a negative result (SC5 path) is a realistic outcome and should be planned for, not treated as an edge case.

## Finding: `fused_marginals` (post-LM marginals) exist in the pinned engine but fluentim does not read them

- **Claim**: The pinned mitsume-core exposes `Conversion::fused_marginals() -> Option<&[f32]>` (forward-backward edge marginals after LM fusion, clamped to [0,1]) alongside `pruned_dag()` (`PrunedDag.marginals` softened T=1.25, `attn_marginals` sharp T=1.0). fluentim's `Converted`/`DagEdge` carry only `marginal` and `attn_marginal`; no fluentim crate references `fused_marginals`. The engine's own `prefix_window` prefers `fused_marginals` and falls back to pruner marginals.
- **Source**: `~/.cargo/git/checkouts/mitsume-engine-0519bcf3e717755a/2eb5023/crates/mitsume-core/src/engine.rs:345,370-377,2154-2162`, `prune.rs:45-56`, `prefix_window.rs:248-250`; `crates/mitsume/src/lib.rs:117-128, 253-272`; `docs/m006-mitsume.md:165,176` (not measured in M006).
- **Confidence**: high for API presence; medium that `fused_marginals` is populated on the `GgmlRuntime::convert` path fluentim calls (the assignment is in the engine's fusion routine; not traced end to end).
- **Why it matters here**: The roadmap risk says the marginals are "uncalibrated CRF values from the pruner, not the internal fused marginals". The fused marginals are in fact publicly reachable without engine changes (LESSONS 008: prove API reachability at research time). Which marginal source M010 uses is an open choice, and adding it changes `Converted`, and therefore the `result hash` definition (`judge.rs:17-24, 141-167`) unless kept out of the hash.

## Finding: The commit rule has one scalar threshold and a separate fixed `hold`; per-depth thresholds need a rule-layer change

- **Claim**: `RuleConfig { threshold_nats, strong_nats, hold, right_context, conditions }`; `hold_reasons` tests `!(v.margin >= cfg.threshold_nats)` per segment independent of its right-context depth; `flush_count` then additionally requires `right_done[i] >= hold`. Right-context depth is computed in `InputMachine` as `n_segments.saturating_sub(i + 2)` (`Counting::Eng`, rightmost still-typed segment excluded) or by `stable_counts`. `hold` is validated to `1..=4` (`HOLD_MAX = 4`).
- **Source**: `crates/rule/src/rule.rs:84-103, 123-159, 178-193`; `crates/rule/src/values.rs:199-209`; `crates/input/src/lib.rs:1046-1048, 1129-1139`.
- **Confidence**: high
- **Why it matters here**: ρ_d replacing `threshold_nats` + `hold` means `met` must depend on the depth `right_done[i]` (currently computed after `hold_reasons`), so the change lands in `fluentim-rule` and `InputMachine::apply_judgment`, shared by IME and replay. `Response.segments[i].margin` is the only confidence slot (named in nats); a probability in [0,1] passes `check_nats` but the key name/semantics no longer fit.

## Finding: `hold` drives most of the flush behaviour (M006 measurement)

- **Claim**: With the previous converter, keystrokes-until-flush mean went 34.425 → 25.565 → 16.911 for hold 3 → 2 → 1 (≈45× the effect of moving the threshold 3.0→2.5); hold rate 72.62 % → 61.76 %; wrong-commit lowest at hold 3 (6.83 %), lines with a wrong commit 50 → 67.
- **Source**: `docs/m006-mitsume.md` § hold; `eval/baseline/own-x86_64-xsmall-hold-sweep.txt` (read only).
- **Confidence**: high (zenz-era numbers; not re-measured on Mitsume — there is no committed Mitsume hold sweep in `eval/baseline/` by filename)
- **Why it matters here**: Removing the fixed `hold` is the dominant lever; the "not worse on wrong-commit" gate (SC2) will be sensitive to how low-depth thresholds are set. The evidence is from the removed zenz converter.

## Finding: The default (`--adapter ime`) path cannot produce curves today

- **Claim**: `--curves cannot be used with --adapter ime` is a usage error; curves run only with `--engine mitsume` (M006 adapter). `--sweep` requires `--typing-split dev` and `--reference`, forbids `--curves/--compare/--slices/--ablation`. `--strong-nats` is IME-only.
- **Source**: `crates/eval/src/cli.rs:38-60, 438-477`.
- **Confidence**: high
- **Why it matters here**: SC1 ("risk-coverage curves of the calibrated marginal judgment and of the margin judgment … for the default converter") needs curves on the IME adapter; the CLI and `cutoff::mitsume_curves` (which builds `ConvertJudge`, `cutoff.rs:341-389`) must be extended, and the curve sweeps only `threshold_nats` over `GAP_GRID`/`MARGINAL_GRID`, not per-depth parameters.

## Finding: The typing replay supports only test and dev; train is parsed but never replayed

- **Claim**: `TypingSplit` is `Test | Dev` (`--typing-split: expected test or dev`); `--typing-split dev` requires `--subset full`. All three UD GSD splits are loaded for the `== data ==` counts. Recorded sizes: train 7050 sentences / 3078 excluded, dev 507 / 223, test 543 / 215 (test replay = 328 lines).
- **Source**: `crates/eval/src/cli.rs:66-80, 355-360`; `crates/eval/src/corpus/ud_gsd.rs:10, 71-72`; `crates/eval/src/lib.rs:120-130, 176-181`; `eval/baseline/m008-mitsume.txt:17-40` (grep only).
- **Confidence**: high
- **Why it matters here**: Scope "fit on the UD GSD train subset" needs a new train replay/labelling path (~3972 typable lines, about 12× test) and a definition of the "train subset" (seeded sample vs full). SC3 exact reproduction requires the fit to be deterministic like the existing byte-identical reports.

## Finding: The wrong-commit metric is line-level, not per-segment

- **Claim**: Wrong-commit rate = implicit flushes after which committed text stops being a gold prefix, counting at most the first such flush per line, ÷ all implicit flushes; hold rate is computed only over lines without a wrong commit. Labels per flushed segment at a given depth are not produced.
- **Source**: `crates/eval/src/typing.rs:1-28, 62-93, 184-189`.
- **Confidence**: high
- **Why it matters here**: Per-depth calibration on a "wrong-commit-versus-hold risk-coverage curve" needs per-(segment, depth) correct/wrong labels from the replay; the existing Totals do not provide them. Non-monotone curves are already noted in M006 ("誤確定のある行は保留率の分母から外れる"), and M006 defined a comparison rule `W(H)` = min wrong-commit among points with hold ≤ H (`docs/m006-mitsume.md` § 比べ方の決まり) that SC1's "states which one is better" could reuse.

## Finding: "unknown-word and reselection holds kept" are both inert on the current default

- **Claim**: `ImeJudge` sets `SegmentView.unknown` from Mitsume only when `CARRY_UNKNOWN_WORD` is true, and it is `false` (dropped by M008 T007 on dev: 3.06 % vs 3.05 %). `InputMachine::apply_judgment` passes an always-empty `reselected` set (an approval flushes at once). M008's ablation shows `reselected off` and `unknown_word off` with 0.00 pt effect.
- **Source**: `crates/mitsume/src/ime.rs:68-74`; `crates/input/src/lib.rs:1042-1048`; `docs/m008-mitsume.md:59-66, 196-197`.
- **Confidence**: high
- **Why it matters here**: The roadmap scope says these holds are "kept"; on the default path they currently contribute nothing, so "kept" means unchanged code, not an active safeguard. The `homophones` hold (carried, `strong_nats = 3.0`, extra context-free conversion of the last segment) and the trailing-English-spelling `margin = 0.0` hold (`ime.rs:14-21, 34-43`) are the active non-threshold holds and both use the `margin` slot semantics (gap in nats) — a marginal/ρ_d judgment must decide what a forced `0.0`/`INFINITY` margin means.

## Finding: "Judge memo and slot caps" refers to a removed component

- **Claim**: No memo or slot caps exist in the current code: `Response.memo` is always `false` in the Mitsume judges, and the only matches for slot/memo caps are in the program SYNTHESIS (zenz-era own runtime: "memo maps and slots are capped (LRU)") and M005 commits (`f9be895`, `3bf246a`). The own runtime and zenz were deleted in M008 T011/T012.
- **Source**: `crates/mitsume/src/judge.rs:273-283`; `grep -rn "slot cap|memo cap|fused_marginals" crates docs` (no code hits); `.project/SYNTHESIS.md:96,154`; `git log -S"slot" -- crates`.
- **Confidence**: high
- **Why it matters here**: Roadmap M010 scope line "Judge memo and slot caps reported by the harness" has no current object; define must rule whether it is dropped, reinterpreted (e.g. the eval's per-line `ConvertCache`/`JudgeCache`, cleared per line, `cutoff.rs:178-264`), or applies to a new cache M010 introduces.

## Finding: The D-Bus harness pins the full default config summary line

- **Claim**: `dbus_harness.py` asserts the exact default summary prefix `fluentim: config: threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, …` and scenes (7) and E6 exercise `hold = 1`, `hold = 9` (→ back to 3) and `stable_k`. `config_txt.rs` pins the defaults to the dev sweep `chosen:` line (`mitsume_defaults_are_the_dev_sweep_choice`). `KEYS` lists the accepted keys in summary order.
- **Source**: `crates/fcitx5/tests/dbus_harness.py:337-343, 887-921`; `crates/fcitx5/src/config.rs:93-108, 238-260`; `docs/m008-mitsume.md:85, 111`.
- **Confidence**: high
- **Why it matters here**: SC4 adds a judgment-selection key and changes `hold`'s role; the harness default line, hold scenes, `config_txt.rs` and the eval's `ime_thresholds()`/`ime_hold()` (which read `fluentim_fcitx5::Settings::default()`, `cli.rs:84-108`) must all move together (LESSONS 005/T005: grep every test pinning a default at plan time).

## Finding: Determinism and report-comparison infrastructure is in place and strict

- **Claim**: Every Mitsume conversion is hashed (FNV-1a over context, reading, candidates, segments, alternatives and DAG edges incl. `attn_marginal` bits) into `result hash`; `--compare` requires the report up to `== latency ==` to be byte-identical; `--default-check <previous> --baseline <file> --report <new>` emits `not higher / not lower` lines and `verdict:` for wrong-commit, AJIMEE, judgment p95, context-bearing exact match, with hold rate, keystrokes, Mozc regression and peak memory reported only. Quality-pass thread count 1 vs 8 gave equal hashes.
- **Source**: `crates/mitsume/src/judge.rs:17-24, 141-167`; `crates/eval/src/default_check.rs`; `crates/eval/src/compare.rs`; `docs/m008-mitsume.md:31-36, 166-184`.
- **Confidence**: high
- **Why it matters here**: SC2's gate maps directly onto `--default-check` (same metrics and "not higher/not lower" wording); it needs a fresh measured pair on the same machine with the owner's quiet-host confirmation (LESSONS 005). Exposing a new marginal field in `Converted` changes or must be kept out of the `result hash` (changing it invalidates `--compare` against M008 baselines).

## Finding: Latency of the extra work is on the critical path

- **Claim**: IME judgment p95 on Mitsume is 13.98 ms (8 threads, 3 passes) vs baseline 65.96 ms; the IME already runs one extra conversion per request for the homophone gap. `fluentim-mitsume-probe` prints candidates, segments, DAG and matched counts for fixed readings without timing.
- **Source**: `docs/m008-mitsume.md:176`; `crates/mitsume/src/ime.rs:34-43`; `crates/eval/src/bin/fluentim-mitsume-probe.rs:1-20`.
- **Confidence**: high
- **Why it matters here**: Reading marginals from the existing conversion is near-free; anything needing extra conversions (or Monte Carlo, out of scope) competes with the SC2 p95 gate. The probe is a cheap tool for checking marginal availability/matching without a full eval.

## Apparent intent

- Inference: the project is moving the commit decision from a fixed structural rule (`hold`) plus an uncalibrated score gap toward a calibrated probability of a segment being final at each right-context depth, while keeping the gap ("margin judgment") as the safe default unless the replay proves otherwise — based on the M010 roadmap entry, `docs/m006-mitsume.md` (hold dominance; marginal prototype; "M010（較正した切りはなしの判定）の判断の材料"), and the owner policy quoted in CHARTER ("変換は Mitsume に任せ、fluentim は確定の判断に集中する", `.project/CHARTER.md:61`).
- Inference: measurement discipline (verbatim reports, dev-only selection, test reported once, deterministic hashes, quiet-host latency) is treated as binding as code — based on `cli.rs` sweep guards ("thresholds are picked on the dev split only, never on the test split"), LESSONS 004/005, and `docs/m00N` citation style.

## Open questions for define

- Which marginal source is "the per-segment marginal statistic from the M006 prototype": keep `attn_marginal` (prototype, measured worse than gap), or allow `PrunedDag.marginals` (softened) / `Conversion::fused_marginals()` (post-LM)? Is a fused-marginal curve in scope?
- "Margin judgment" in SC1/SC2: is it the current default (Mitsume gap, `threshold_nats 1.0`, `strong_nats 3.0`, `hold 3`, IME adapter), i.e. the baseline the marginal judgment must not be worse than?
- What is the "UD GSD train subset" (full typable train ≈3972 lines, or a seeded sample) and what is the calibration target per depth (e.g. a max wrong-commit risk, or matching the margin judgment's hold rate as in M006/M008 selection rules)?
- How are depths bucketed (0, 1, 2, ≥3?) and what replaces `hold` at depth 0 (the rightmost-but-one segment), given `Counting::Eng` already excludes the still-typed segment?
- How should forced margins behave under the marginal judgment: trailing English spelling (`0.0`), decided fixed spans (`INFINITY`), length-bound responses, and the homophone hold (`strong_nats`, gap-based)?
- Config surface: new key name/values for selecting the judgment, whether `threshold_nats`/`hold` remain user-settable when the marginal judgment is default, and what the harness default summary line becomes.
- "Judge memo and slot caps reported by the harness": drop (component removed in M008), or reinterpret?
- LocalAgreement: as an optional extra condition, which agreement (consecutive judgments' segment surface/boundary equality, i.e. close to `stable_k`/`carry_survival`) and is it ever eligible for the default?
- Should exposing marginals change the `result hash` (breaking `--compare` against M008 baselines) or be kept outside it like `MitsumeSegment.unknown`?

## Blocked areas

- Test, build and evaluation results — not run, by owner constraint (static evidence only); all quality/latency numbers above are copied from committed docs/baselines, not reproduced.
- Whether `fused_marginals` is populated on the `GgmlRuntime::convert` path fluentim uses — not traced end to end in the engine (assignment found in the fusion routine only).
- D-Bus harness behaviour — not run (needs fcitx5 and a built package).
