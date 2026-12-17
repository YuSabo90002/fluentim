# Intent — fluentim M008 mitsume-conversion (Mitsume becomes the default converter)

<!-- Written by /gsd-path-define. Every downstream agent reads this first.
     Constraints and vetoes here override everything downstream. -->

Lane: milestone   <!-- derived from ROADMAP.md M008 (re-slice approved 2026-12-16, checkpoint d044272); the entry lists one RESEARCH open question, so milestone-scoped research and decide run before planning -->

Review panel: off

Finding skeptics: off

Surfaces: evaluation command, fcitx5 IME, installed package

## Summary

Mitsume (the pinned mitsume-engine with its ggml, mitsume-v1-nano weights and its Mozc OSS + SudachiDict lexicon), embedded in the IME under the 2026-12-16 charter correction, becomes the default converter of the IME and the evaluation in place of the sweet-engine dictionary, lattice/converter and zenz reranking. It is selectable beside the old converter until the evaluation, measured back to back on the quiet host before the old path is deleted, shows it not worse; then it is made default, the old converter path, `sweet-dictc` and the Nix dictc step are deleted, the margin thresholds are re-fitted by one committed dev-split sweep command, `english.dat` is built reproducibly in Nix from fluentim's SCOWL list, and Mitsume's licence notices are installed.

## Problem

The IME still converts with sweet-engine's dictionary and lattice (`fluentim-rule` uses `sweet_engine::{Conversion, Converter, Dictionary}`, the addon probes `system.dict` built by `sweet-dictc`), reranked by zenz on fluentim's own runtime. M006 measured Mitsume better on every metric (AJIMEE 90.76 % vs 73.37 %, wrong-commit 1.81 % vs 6.83 %, p95 16.55 vs 60.46 ms, RSS 308 vs 865 MiB), but only inside the evaluation; the program cannot drop sweet-engine (M009) or build the calibrated cut-off on Mitsume's marginals (M010) until Mitsume is the IME's converter.

## Users

The owner (single developer and daily user of fluentim on x86_64-linux fcitx5). Daily typing — including edit mode and English words + Space — must keep working; the owner reads the evaluation command's comparison and lists.

## Success criteria

1. The evaluation command's comparison on the same machine shows Mitsume as default with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher than the previous default and the recorded baseline, with hold rate, keystrokes until flush, Mozc regression accuracy and resident memory reported.
2. The evaluation command reports the conversion-context judgment's accuracy on the context-bearing evaluation items not lower than the previous default's, and lists every sweet-engine lattice extra and dropped table as carried by Mitsume or dropped with its measured effect.
3. In the fcitx5 IME installed from the Nix package, typing with the default configuration converts through Mitsume, and the D-Bus harness passes.
4. The installed package carries the Mitsume, Mozc, SudachiDict, Unicode and (when shipped) ggml notices and an `english.dat` whose documented rebuild command from the SCOWL list reproduces it byte for byte; the provenance, Nix output and privacy checks pass.
5. No fluentim crate imports sweet-engine's converter or dictionary types, no `sweet-dictc` crate or Nix dictc step remains, and no fluentim crate reads any of the sweet-authored tables or the two `eval/*.tsv` files.
6. The re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly.
7. The IME's run-time path links no external inference library other than the pinned mitsume-engine (with its ggml) permitted by the 2026-12-16 charter correction.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | ordering | criterion SC1 | Owner ruling "消す前に測って報告を残す (推奨)": the previous default (sweet-engine + zenz, current thresholds) and the Mitsume default are measured back to back with the same arguments on the owner's quiet host after an explicit owner confirmation (LESSONS 005), and both reports are committed before the old converter path, `sweet-dictc` and `system.dict` are deleted; comparisons after the deletion only read those committed reports (`--versus`/`--against`) |
| E2 | SC1 | precision | criterion SC1 | Zero tolerance at the printed two decimals: wrong-commit not higher, AJIMEE not lower, judgment p95 not higher than both the previous default's back-to-back report (E1) and the recorded baseline `eval/baseline/x86_64-xsmall.txt` (M004) |
| E3 | SC2 | boundary | criterion SC2 | "Context-bearing evaluation items" are the AJIMEE items with a non-empty `context_text` (100 of 200 in the pinned data); the report prints exact-match accuracy on them for Mitsume and for the previous default; not lower, zero tolerance |
| E4 | SC2 | empty | criterion SC2 | Owner ruling "固定区間と英語は必須、保留条件は測って決める (推奨)": the homophone, disagreement, unknown-word and reselected hold conditions and `strong_nats` are each listed as carried onto the Mitsume path or dropped, with the measured effect of each on the evaluation, like the lattice extras (numbers, width, spelling, katakana) and the dropped tables (`compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `emoji.tsv`) |
| E5 | SC3 | adjacency | criterion SC3 | Same ruling (E4), with C9: edit-mode fixed spans and English spellings (`judge_spelled`) work on the Mitsume path before it becomes default — English is decided by fluentim's SCOWL classification (M007) and each spelling is passed through as its own segment with the typed case, the remaining reading converted by the pinned engine's public reading `convert`; Mitsume's own keys/English path (`open_keys`) is not used; the D-Bus harness's edit-mode and English + Space scenes pass with Mitsume as default |
| E6 | SC3 | concurrency | criterion SC3 | Owner ruling "IME の設定で繰り返し同じ・同時実行しない (推奨)": with the IME's thread setting, repeated runs of the same input give identical Mitsume results (checked by a test); the model switch never lets two Mitsume engines convert at the same time (the old engine stops before the new one judges); equality across different thread counts is not required |
| E7 | SC4 | idempotency | criterion SC4 | Owner ruling "全語に同じ頻度を付け、値は評価で選ぶ (推奨)" as corrected by C9 "fluentim の英語判定を使う (推奨)": `english.dat` is built in Nix (not committed) from the SCOWL list with one fixed uniform count for every word, documented with the rebuild command; two builds are byte-identical and the documented rebuild command reproduces the installed file byte for byte; it is installed with the package but recorded in `docs/` as not used by the IME (the IME's English comes from fluentim's SCOWL classification, E5); no evaluation-based count selection |
| E8 | SC5 | empty | criterion SC5 | Absence check: search space = every workspace crate except `crates/engine` (sweet-engine itself, deleted in M009) — src, tests, build.rs, Cargo.toml — plus `nix/` and `flake.nix`; check = grep for `sweet_engine::` converter/dictionary/lattice imports (`Conversion`, `Converter`, `Dictionary`, `lattice`, `dict`), a `sweet-dictc` crate/member/step, and the names of the five sweet-authored tables, `emoji.tsv`, `eval/everyday.tsv`, `eval/newwords.tsv` in read paths; absent = zero matches |
| E9 | SC6 | idempotency | criterion SC6 | Owner ruling "開発分割で1コマンドの格子探索 (推奨)": one documented command searches a grid of threshold values on the dev split only (like M006's `--curves`), applies a written selection rule, and prints the chosen values; rerunning it reproduces the committed sweep output byte for byte; the test split is used only for the final report |
| E10 | SC7 | empty | criterion SC7 | Absence check: search space = `Cargo.lock` and the `.#fluentim` Nix closure; check = no `candle`/`onnxruntime`/`llama`/`tract` package and ggml present only as built by mitsume-ggml at the pinned revision; absent = zero other inference libraries |
| E11 | SC3 | encoding | dismissed | Key handling, case and width before the converter are the M007 own composer's, unchanged by this milestone and covered by the D-Bus harness — except the one composer fix of C11: `english_tail` no longer starts its word search at a boundary the judge decided for the spelling being typed |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | fetch anything from the network or use the user's input log as data | criterion SC1 | Charter privacy veto; evaluation and IME run offline from Nix-pinned data |
| N2 | SC3 | learn from the user's typing (Mitsume input history, user lexicon, any learning feature) | judgment | Charter veto on learning and user dictionaries: the reviewer checks the IME configures Mitsume with history and user features unfed and that nothing typed is persisted for conversion |
| N3 | SC4 | rebuild, alter or curate Mozc, SudachiDict or Mitsume data, or drop their attribution | criterion SC4 | Charter veto; only `english.dat` is rebuilt, from SCOWL |
| N4 | SC1 | hide a metric that got worse | criterion SC1 | Every reported metric is printed for both converters; the verdict rule is E2/E3 |
| N5 | SC3 | silently change what the owner sees or commits while typing | judgment | The reviewer checks every D-Bus harness or test case changed by the converter switch is recorded in `docs/` with the reason, and every dropped hold condition or extra appears in the SC2 list |
| N6 | SC2 | mark a hold condition, lattice extra or table as carried without measuring it, or drop one without listing it | criterion SC2 | Every item in E4 has a line with carried/dropped and its measured effect |
| N7 | SC5 | keep the old converter or dictionary alive by copying sweet-engine converter/dictionary code into a fluentim crate | judgment | The reviewer checks the Mitsume path does not reintroduce sweet-engine lattice/dictionary code under another name (provenance) |
| N8 | SC6 | pick thresholds on the test split or commit values the sweep command did not print | criterion SC6 | The committed values equal the sweep's printed choice on the dev split (E9) |
| N9 | SC7 | build or load any mitsume-engine or ggml other than the pinned revision, or fetch one at build or run time | criterion SC7 | The Nix inputs pin one revision; nothing is downloaded at run time |

## Scope: in

- Embedding the pinned mitsume-engine (mitsume-core, mitsume-ggml and ggml at the pinned revision) with mitsume-v1-nano in the IME's Nix package and addon as a converter selectable beside the old one, under the 2026-12-16 charter correction; edit-mode fixed spans and English spellings supported on it (E5); deterministic repeated results and no concurrent engines (E6); then made default after the evaluation passes
- The back-to-back quiet-host measurement of the previous default and Mitsume, committed before deletion (E1), with context-bearing accuracy (E3) and the carried/dropped list with measured effects (E4)
- `fluentim-rule` and the addon's dictionary probe stop using `sweet_engine::{Conversion, Converter, Dictionary}`; `sweet-dictc` and the Nix dictc step deleted once Mitsume is default; the evaluation's previous-default path removed accordingly
- Number, width, spelling and katakana handling taken from Mitsume or explicitly dropped, with the measured effect of each sweet-engine lattice extra reported
- The conversion-context judgment carried over onto the Mitsume path at no lower quality (by Mitsume's own left-context conditioning or by keeping the zenz scorer for it, per the RESEARCH question)
- Re-fitting `threshold_nats` / `strong_nats` (or recording `strong_nats` dropped per E4) by one committed dev-split sweep command (E9), as its own step
- `english.dat` built in Nix from fluentim's SCOWL list with `mitsume-english` and one fixed uniform count, installed but recorded as unused by the IME (E7, C9)
- Installed licence notices for mitsume-engine and weights (Apache-2.0), the embedded Mozc BSD-3-Clause and Unicode License v3 tables, ggml (MIT), the Mozc and SudachiDict notices aligned to Mitsume's lexicon; provenance and Nix output checks updated for them
- Removing the sweet-authored tables (`compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`), `emoji.tsv`, `eval/everyday.tsv` and `eval/newwords.tsv` from every fluentim read path, with their evaluation effect reported (user ruling "すべて捨て、影響を評価で示す（推奨）")
- One composer fix in `fluentim-input` (C11): `english_tail` does not start its English-word search at a decided boundary whose right neighbour is the pending English-spelling segment the judge cut for the word being typed, so `kyouhatest` + Space commits the Japanese left part then `test ` on the Mitsume default (D-Bus scenes (28), (L7)); the C5 short-word case (`kyouhais` → `今日はis `) keeps working
- D-Bus scene (18) (Ctrl+J cycle shows a candidate with another boundary) recorded in `docs/m008-mitsume.md` § N5 as a converter-switch change (Mitsume candidates share their segment's range); on Mitsume it is replaced by a check that the boundary is changed with the arrow keys; README.md and docs/walkthrough.md text about cycling to another boundary fixed (C11)
- DOCS-AUDIT #9, #10, #11 (README.md:24 and docs/walkthrough.md still show `GitHub` + Space committing `GitHub `): fix-doc in this milestone

## Scope: out (vetoes)

- Porting Mitsume's networks or lattice to fluentim's own runtime (charter correction 2026-12-16: "no port is planned")
- Any external inference library other than the pinned mitsume-engine and its ggml; GPU inference (charter veto)
- fluentim's own dictionary compiler and candidate generator (2026-12-15 correction)
- Rebuilding or curating Mozc, SudachiDict or Mitsume data beyond the `english.dat` rebuild from SCOWL (charter veto)
- A change of the cut-off judgment statistic (M010)
- Moving `paths`, renaming the C ABI and deleting the sweet-engine crate (M009); deleting the `eval/everyday.tsv` / `eval/newwords.tsv` files themselves (DOCS-AUDIT #1, #2 stay queued, planned no)
- Learning and user dictionaries (charter veto); prediction (not carried over)
- Bit-identical results across different thread counts (E6)
- Do not break: edit mode, English word + Space, preedit and implicit-commit behaviour (D-Bus harness); the M005 zenz and M006 Mitsume evaluation baselines' `--compare` reproducibility until the step that deliberately removes the old path

## Constraints

- Linux x86_64 only, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake, CPU only (charter, as corrected 2026-12-12)
- External inference libraries stay vetoed except the pinned mitsume-engine with its ggml, now allowed in the evaluation and the IME's installed run-time path (charter corrections 2026-12-15, 2026-12-16)
- Third-party data keep their licences and attribution (Mozc, SudachiDict, Mitsume, Unicode, ggml, SCOWL)
- No network access and no use of the user's input log as data (charter privacy veto)
- Latency is measured only on the owner's quiet host after an explicit owner confirmation (LESSONS 005); OS-measured quantities stay in measured sections exempt from repeat identity (LESSONS 004)
- Task Verifies use `CHECK_PRIVACY_SCOPE=generated`; the strict privacy tree check runs in the project Verify (LESSONS 006)
- A new tracked `.tsv` needs a `scripts/privacy-tsv-allowlist.tsv` row; a task that changes a default or deletes files greps tests and allowlists for it at plan time (LESSONS 005); a task that drops a word or data source lists the pinned test and harness inputs from it at plan time (LESSONS 007)
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M008

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace (8 crates) plus fcitx5 C++ addon via Nix flake (x86_64-linux only). The IME: `fluentim-input` (own composer and SCOWL English since M007) builds a `JudgeTicket` (left context = last 200 chars of its own commits, reading, edit-mode `fixed` spans, `cut`, English `spellings`) → `fluentim_rule::Engine` (sweet-engine `Converter` n-best + own-runtime zenz scoring with 40-char context, homophone gaps) → `hold_reasons`/`flush_count` (`threshold_nats` 2.7, `strong_nats` 1.39, `hold` 3). sweet-engine reaches fluentim in `rule/src/engine.rs`, `fcitx5/src/lib.rs` (`Dictionary` probe, `paths`) and `sweet-dictc`. Mitsume (mitsume-core + mitsume-ggml at rev 2eb50237…, `.#mitsume-v1-nano`) runs only in `fluentim-eval --engine mitsume` through `MitsumeJudge`, which ignores fixed spans and English spellings and holds only by `threshold_nats`/`hold`; its LM reads up to 120 chars of left context. `english.dat` needs "word TAB count" input; SCOWL has bare words. Two concurrent Mitsume engines in one process are not repeatable; determinism shown only at 1 thread. Installed notices and the provenance check cover none of Mitsume's components.
- **Must not break**: IME typing behaviour and D-Bus harness; privacy and provenance checks; evaluation baselines' reproducibility until deliberately retired.
- **Doc-vs-code rulings**: DOCS-AUDIT #1, #2 fix-code, planned no (queued for M009); #3, #6 accept-drift; #4, #5 done (T005); #7, #8 done (M007 T002); #9, #10, #11 fix-doc "fix-doc（M008 で文書を直す）(推奨)", planned no until this milestone's plan absorbs them.
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- Embedding mitsume-engine brings its ggml/C++ build into the Nix IME package and the fcitx5 addon; M006 found two Mitsume engines converting concurrently in one process not repeatable while the IME's model switch runs two engines at once, and showed determinism only at 1 thread
- Mitsume may lack left-context conditioning equal to today's conversion-context judgment, keeping the zenz scorer (and its CC BY-SA notice) in the IME
- Mitsume's segmentation changes the cut-off rival sets; uncaught, this raises wrong commits before the re-fit; `strong_nats` has no effect on the current Mitsume adapter
- Hidden sweet-engine lattice heuristics and dropped tables may carry more everyday accuracy than the public corpora exercise; UD GSD replay excludes lines with digits or Latin letters, so numbers and English are barely exercised
- English typed inside a Japanese reading depends on fluentim's SCOWL classification (as today); Mitsume's own English candidates (`open_keys`) are not available through the pinned engine's public Rust API (T001 finding, C9)
- With an empty left context, Mitsume's output for the same reading was seen to vary across builds and key histories (`きょう` → 居/渠/虚, 今日/橋; T010 investigation, 2026-12-17), not yet explained; it bears on E6 (repeat identity) and on which word the judge decides early
- M006's latency comparison was taken on different days and at different thread counts; E1 re-measures back to back

## Open questions

- [RESEARCH] Does Mitsume carry left-context conditioning equivalent to the conversion-context judgment (measured on the E3 items), or must fluentim keep zenz for it — and if not needed, do the zenz models, their notices and the `zenz_model` setting leave the installed package in M008?

## Corrections

- C1 2026-12-16: "そのまま組み込む — 固定版の mitsume-engine（ggml を含む）を IME に入れます。最も速く、M006 で測った数字がそのまま使えます。ただし憲章の禁止に例外を足す訂正（成功条件 5 の書き換え）が必要です。" (roadmap NEEDS-USER; CHARTER correction 2026-12-16, roadmap re-slice approved "承認して M008 を再開 (推奨)", checkpoint d044272)
- C2 2026-12-16: "fix-doc（M008 で文書を直す）(推奨)" (DOCS-AUDIT #9, #10, #11)
- C3 2026-12-16: "消す前に測って報告を残す (推奨)" (E1)
- C4 2026-12-16: "固定区間と英語は必須、保留条件は測って決める (推奨)" (E4, E5)
- C5 2026-12-16: "開発分割で1コマンドの格子探索 (推奨)" (E9)
- C6 2026-12-16: "IME の設定で繰り返し同じ・同時実行しない (推奨)" (E6)
- C7 2026-12-16: "全語に同じ頻度を付け、値は評価で選ぶ (推奨)" (E7; after the owner asked "なんで頻度情報必要なんだっけ" and the count's five uses in mitsume-core `english.rs` were explained)
- C8 2026-12-16: "承認して調査へ (推奨) — あなたの 7 つの判断をそのまま記録し、成功条件はロードマップどおりです。E2 の許容 0 は、M006 の差（例: p95 16.6 対 60.5 ms）から見て十分余裕があります。" (intent approved, incl. proposed E2, E3, E8, E10, E11 and N1–N9)
- C9 2026-12-16: (build recovery, T001 blocked) owner asked "え、なんでだ", then ruled "fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。" — the pinned engine exposes `open_keys` with LM fusion only through `mitsume-ffi` host LM callbacks; its ggml LM pieces are private (T001 Log). Effect: E5, E7, Scope in and Risks above; C7's evaluation-based count selection is withdrawn
- C10 2026-12-16: "承認して計画の直しへ (推奨) — あなたの判断をそのまま書いただけで、成功条件は変えていません。承認すると、影響を受けるタスクだけを直します。" (C9 approved)
- C11 2026-12-17: (build recovery, T010 blocked: on the Mitsume default `kyouhatest` + Space committed `今日hatest `; cause: at `kyouhates` the judge decides the left `きょう` alone, then `english_tail` (`crates/input/src/lib.rs`) re-scans from that decided boundary and makes `hatest` English — T010 Log) owner rulings: "切り替えを保留して調べる — build を blocked にして止め、原因（閾値 1.0 で今日が早く確定するのか、綴りの判定か）を先に調べてから決める。"; "入力側を直す (推奨) — english_tail が「打っている途中の綴りのために判定が入れた区切り」を探し始めに使わないようにする。調査で既定 1.0 で 4/4 成功、fluentim-input のテストも全部通ることを確認済み。ただ INTENT の E11 が「入力の内側はこの milestone で変えない」としているので、define で Corrections を足してから plan で修正タスクを足す。"; on scene (18): "そんな仕様知らんが。方向キーで区切り指定だで", then "N5 に記録し文書も直す (推奨) — (18) は変換器の切り替えによる変化として docs/m008-mitsume.md の N5 に理由つきで記録し、Mitsume では (18) を「区切りは方向キーで変える」確認に置き換える。README と walkthrough の「巡回で区切りの違う候補」の文も直す。" — Effect: E11 (one composer fix), Scope in (two items), Risks (Mitsume output variation); success criteria unchanged; thresholds stay the T008 sweep choice (N8)
- C12 2026-12-17: "承認して計画の直しへ (推奨) — あなたの判断をそのまま書いただけで成功条件は変えていない。承認すると plan の build-repair で、T010 の前に入力側の修正タスクを足し、T010 の files（eval のテスト 3 つ、README/walkthrough）を直す。" (C11 approved)
