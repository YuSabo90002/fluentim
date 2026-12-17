# Intent — fluentim M010 marginal-cutoff (calibrated per-depth marginal cut-off judgment)

<!-- Written by /gsd-path-define. Every downstream agent reads this first.
     Constraints and vetoes here override everything downstream. -->

Lane: milestone   <!-- derived from ROADMAP.md M010; the entry lists no open questions, so planning follows define directly -->

Review panel: off

Finding skeptics: off

Surfaces: evaluation command, fcitx5 IME

## Summary

fluentim gains a second cut-off judgment, the "marginal judgment": each candidate-0 segment gets the per-segment marginal statistic of the M006 prototype (match to the pruned-DAG edge with equal start, end and surface), read from Mitsume's post-LM `fused_marginals` (falling back to `attn_marginal`, recorded, when the engine returns none), on the default Mitsume path in both the evaluation and the IME. Per right-context depth d ∈ {0, 1, 2, ≥3} a threshold ρ_d replaces `threshold_nats` plus the fixed `hold`; the calibration is fitted on a seeded 1000-line sample of the typable UD GSD train lines, ρ_d is chosen on dev (lowest hold rate whose dev wrong-commit rate is not higher than the margin judgment's), and the test split is only reported. The evaluation prints risk-coverage curves of the marginal and margin judgments on the test split for the default converter and says which is better. The marginal judgment becomes the IME default only when the same-machine `--default-check` shows it not worse than today's margin default; otherwise the negative result is recorded and the margin judgment stays default. Either judgment is selectable with a new `judgment` key in `config.txt`.

## Problem

The IME commits a leading segment when its gap (top-1/top-2 score difference in nats) is at least `threshold_nats` and at least `hold` (3) further segments stand to its right. The fixed `hold` dominates flush behaviour and the gap is not a calibrated probability. M006 prototyped a per-segment marginal (`attn_marginal`, single threshold, no depth calibration) and found it worse than the gap (`docs/m006-mitsume.md`). The program charter SC4 asks for a cut-off judgment computed by fluentim's own inference with its calibration data and method in the repository; M010 is the last roadmap entry and must deliver it or record that it does not beat the margin judgment.

## Users

The owner (single developer and daily user of fluentim on x86_64-linux fcitx5). Daily typing and the existing `config.txt` must keep working; the owner reads the evaluation output to decide the default.

## Success criteria

1. The evaluation command, run on the UD GSD test split with the default converter (Mitsume through the IME adapter), prints risk-coverage curves (wrong-commit rate versus hold rate) of the calibrated marginal judgment (fused marginals) and of the margin judgment (today's default gap rule), plus the uncalibrated `attn_marginal` curve alongside, and prints one line stating which judgment is better under the M006 comparison rule W(H) (minimum wrong-commit rate among points with hold rate ≤ H) at the margin default's test hold rate; the marginal statistic's source (`fused` or the recorded `attn` fallback) and its unmatched-segment count are printed.
2. The evaluation command's `--default-check` on the same machine (previous = the margin default report, baseline = `eval/baseline/x86_64-xsmall.txt`, report = the default after M010) prints wrong-commit rate not higher, AJIMEE exact match not lower and judgment p95 not higher, with hold rate and keystrokes until flush reported, and ends `verdict: pass`. When `--compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical` (converter output unchanged, result hash unchanged), the committed `eval/baseline/m008-mitsume.txt` is the previous report; a new latency measurement happens only for a changed default and only on a quiet host after explicit owner confirmation. When the margin judgment stays default, the file-only `--default-check` reproduces `eval/baseline/m008-default-check.txt` byte for byte.
3. The calibration data selection (the seed and the 1000 chosen typable UD GSD train lines, reproducibly derived), the calibration command, the fitted parameters per depth (0, 1, 2, ≥3), the chosen ρ_d with the dev selection line, and the calibration curve are committed as new files; rerunning the documented calibration command reproduces the committed parameter file byte for byte (charter SC4). The rerun is done once, as the calibration task's authoritative isolated Verify; the project Verify cites that recorded result and does not rerun it.
4. In the fcitx5 IME with the default configuration, the default cut-off judgment decides flushes; when the marginal judgment is default it flushes by ρ_d without the fixed `hold` rule. `judgment = margin` and `judgment = marginal` in `config.txt` select either judgment, the settings summary line shows `judgment`, an existing `config.txt` carrying `threshold_nats` or `hold` keeps loading without a new warning, and the D-Bus harness passes with both values.
5. `docs/` records the outcome of the marginal-judgment measurement (curves, dev selection, test comparison, default decision); when the outcome is negative, the record says that the margin judgment stays default, and the IME default is unchanged.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | boundary | criterion SC1 | "Better" is decided by W(H) at the margin default's test hold rate (the M006 rule, `docs/m006-mitsume.md` § 比べ方の決まり); ties favour the margin judgment (it stays default) |
| E2 | SC1 | empty | criterion SC1 | Owner ruling "fused を主にし attn も並べる (推奨)": when the engine returns no `fused_marginals`, the statistic falls back to `attn_marginal` and the report states the source |
| E3 | SC1 | adjacency | criterion SC1 | A segment with no matching DAG edge gets 0 and is counted as unmatched, as in the M006 prototype; the count is printed |
| E4 | SC2 | idempotency | criterion SC2 | Owner ruling "hash に入れない (推奨)": fused marginals stay out of `result hash`, so `--compare` against `m008-mitsume-reduced.txt` proves the converter output unchanged and the M008 report is reused as the previous report |
| E5 | SC2 | precision | criterion SC2 | Zero tolerance: printed values are compared as printed (M008 `--default-check` rule); equal counts as not worse |
| E6 | SC3 | idempotency | criterion SC3 | Rerunning the calibration command reproduces the parameter file byte for byte; fixed-point printing, fixed seed, deterministic order |
| E7 | SC3 | boundary | criterion SC3 | Owner ruling "0, 1, 2, 3 以上 (推奨)": depth buckets 0, 1, 2 and ≥3, depth as counted today (`Counting::Eng`, the still-typed rightmost segment excluded) |
| E8 | SC3 | ordering | criterion SC3 | Owner ruling "seed 付き 1000 行 (推奨)": 1000 typable train lines chosen by a fixed seed; the choice is reproducible and committed |
| E9 | SC3 | boundary | criterion SC3 | Owner ruling "誤確定を margin 以下に (推奨)": ρ_d is the dev point with the lowest hold rate whose dev wrong-commit rate is not higher than the margin judgment's; the test split is never used for selection |
| E10 | SC4 | adjacency | criterion SC4 | Owner ruling "judgment のキーを足す (推奨)": under `judgment = marginal`, `threshold_nats` and `hold` are accepted and unused, with no warning |
| E11 | SC4 | empty | criterion SC4 | No `judgment` key → the default judgment; an invalid value → one warning line and the default, as for other keys |
| E12 | SC4 | concurrency | criterion SC4 | Owner ruling "そのまま残し ablation で報告 (推奨)": the homophone hold (`strong_nats`), the forced hold of a trailing English spelling and the always-met decided spans apply unchanged under both judgments |
| E13 | SC5 | boundary | criterion SC5 | A mixed result (any `--default-check` line `no`) counts as negative: the margin judgment stays default and the record says so |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | choose or tune any threshold on the test split | criterion SC3 | Calibration on train, ρ_d on dev, test reported once (E9) |
| N2 | SC2 | change the converter's output or the margin judgment's behaviour while adding the marginal judgment | criterion SC2 | `--compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical` |
| N3 | SC3 | commit parameters that a rerun cannot reproduce | criterion SC3 | Byte-identical rerun in the task's isolated Verify |
| N4 | SC4 | break or newly warn on the owner's existing `config.txt` | criterion SC4 | E10, E11; the harness default summary line changes only by the added `judgment` field |
| N5 | SC5 | switch the default silently or on a negative or mixed result | criterion SC5 | The default changes only with `verdict: pass` from the same-machine `--default-check` |

## Scope: in

- The per-segment marginal statistic (M006 prototype matching) computed on the default Mitsume path in both the evaluation and the IME, from `fused_marginals` with the recorded `attn_marginal` fallback; `attn_marginal` also shown on the curves
- Depth thresholds ρ_d (d = 0, 1, 2, ≥3) replacing `threshold_nats` plus the fixed `hold` under the marginal judgment, in the rule layer shared by the IME and the replay
- LocalAgreement as an optional extra condition: owner ruling "今の stable_k=2 を使う (推奨)" — the existing `stable_k = 2` overlaid on the marginal judgment, measured as one replay point; a default candidate only if it wins
- Ablation on the replay of the top-1/top-2 score gap and the homophone gap; the unknown-word and reselection holds kept as they are
- Calibration: per-depth fit on the seeded 1000-line typable UD GSD train sample, ρ_d chosen on dev, report on test, from the wrong-commit-versus-hold risk-coverage curve, with exact reproduction
- A first measurement comparing the calibrated marginal judgment with the margin judgment on the replay before the IME switch is wired
- The `judgment = margin | marginal` key; the margin judgment kept selectable; a negative result recorded with the margin judgment kept default
- DOCS-AUDIT fix-doc #2, #3, #4, #6, #7 (owner ruling "古い 4 件とメモのパスを直す (推奨)")

## Scope: out (vetoes)

- "Judge memo and slot caps reported by the harness" — owner ruling "範囲から外す (推奨)": the zenz-era memo and slot caps were deleted in M008 T011/T012; nothing remains to report
- Monte Carlo marginalisation over sampled reading continuations (CPU-only and latency vetoes)
- Training a model or head (charter correction 2026-12-13, separate repository)
- Mitsume's `prefix_window` as a commit mechanism
- Changes to the converter or the conversion-context judgment; fused marginals do not enter `result hash`
- Editing or re-measuring any committed report under `eval/baseline/` — "測り直しは最小限で"; new reports are added as new files
- Recalibrating the homophone hold in marginal terms (owner ruling "そのまま残し ablation で報告 (推奨)")
- Network access, learning from the user, user dictionaries (charter privacy veto)
- External inference libraries other than the pinned mitsume-engine with its ggml; GPU inference; aarch64 work (charter)

## Constraints

- Linux x86_64 only, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake, CPU only (charter)
- Latency is measured only on a quiet host after explicit owner confirmation (LESSONS 005); quality-only runs use `--latency-passes 0`
- Heavy runs once: coders skip running the full Verify locally ("T002 は手元の検査を省く"); the calibration rerun happens once as the task's isolated Verify; the project Verify does not repeat calibration, sweeps or curve runs and cites the recorded results
- The calibration task sits after the replay and rule code it depends on is final, so ρ_d is not recomputed
- Task Verifies use `CHECK_PRIVACY_SCOPE=generated`; the strict privacy tree check runs in the project Verify (LESSONS 001, 006)
- A task that changes a default greps every test, harness line and doc pinning it (`dbus_harness.py`, `config_txt.rs`, the eval's IME defaults) and includes them in its files (LESSONS 005)
- Engine API reachability (`fused_marginals` on the `GgmlRuntime::convert` path) is proven by the first task before anything depends on it (LESSONS 008)
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M010

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace (`crates/{eval,fcitx5,input,log,mitsume,paths,rule}`) plus the fcitx5 C++ addon via the Nix flake; Mitsume (pinned mitsume-engine rev 2eb5023) is the only converter. The IME judge `fluentim_mitsume::ImeJudge` uses the gap (`threshold_nats 1.0`, `strong_nats 3.0`, `hold 3`, `stable_k 1`); `hold_reasons` tests one scalar threshold and `flush_count` requires `right_done >= hold` (`crates/rule/src/rule.rs`, `crates/input/src/lib.rs:1024-1150`), shared by the IME and the replay. The M006 marginal (`MitsumeConfidence::Marginal`, `attn_marginal`) is reachable only through the M006 adapter and `--curves`; `--curves` refuses `--adapter ime`; the replay supports test and dev only; wrong-commit is counted per line. `Conversion::fused_marginals()` exists in the pinned engine and is not read. `CARRY_UNKNOWN_WORD = false` and the reselected set is always empty. The harness pins the default summary line. M009's project Verify passed on an identical product tree (d14c39e).
- **Must not break**: IME typing and the D-Bus harness; `config.txt` compatibility; converter output (`compare: identical` against `m008-mitsume-reduced.txt`); `--default-check` reproduction; privacy, provenance and Nix output checks.
- **Doc-vs-code rulings**: DOCS-AUDIT #2, #3, #4, #6, #7 fix-doc in M010 (planned no); #1, #5, #8 accept-drift.
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- The marginals may not separate correct from wrong flushes better than the gap (M006 measured `attn_marginal` worse); a negative SC5 outcome is realistic
- `fused_marginals` may be unpopulated on the convert path fluentim uses; the fallback keeps the work going but weakens the case
- Marginals over a partial reading mid-sentence may be unstable; per-depth calibration must absorb it, and deep buckets have less data
- UD GSD may overlap Mitsume's training data, flattering absolute numbers (reported relatively)
- Removing the fixed `hold` is the dominant lever; low-depth ρ_d set loosely raises wrong-commit and fails SC2

## Open questions

- None

## Corrections

- C1 2026-12-17: owner ruling at M010 define, the selected option verbatim: "fused を主にし attn も並べる (推奨) — 較正と既定の判断には fused_marginals を使い、曲線では attn_marginal も並べて比べます。M006 で負けた値だけに賭けずに済みます。fused が値を返さないときは attn に戻し、そのことを記録します。"
- C2 2026-12-17: owner ruling at M010 define, the selected option verbatim: "誤確定を margin 以下に (推奨) — dev での誤確定率が今の margin 判断を超えない ρ_d のうち、保留率がいちばん低いものを選びます。SC2 の「誤確定は高くならない」という関門にそのまま合います。"
- C3 2026-12-17: owner ruling at M010 define, the selected option verbatim: "0, 1, 2, 3 以上 (推奨) — 今の既定 hold = 3 に合わせて 4 つの区分にします。区分ごとのデータ量も確保しやすいです。"
- C4 2026-12-17: owner ruling at M010 define, the selected option verbatim: "打てる行をすべて (推奨) — 打てる行の約 3972 行をすべて使います。標本の選び方を決めなくてよく、同じ結果を再現しやすいです。replay の時間は test の約 12 倍です。" (superseded by C6)
- C5 2026-12-17: owner request verbatim: "計算時間を試算して"; owner question verbatim: "これ計算し直しとか起きなくて一回だけよね" — answered: two runs in the normal course (calibration once, the SC3 reproduction once as the task's isolated Verify; the project Verify does not rerun)
- C6 2026-12-17: owner ruling at M010 define, the selected option verbatim: "seed 付き 1000 行 (推奨) — 2 回合わせて約 10〜25 分です。test の約 3 倍の量があります。選ばれた行は再現できるように決まります。"
- C7 2026-12-17: owner ruling at M010 define, the selected option verbatim: "そのまま残し ablation で報告 (推奨) — この 3 つは、周辺確率の閾値とは別の条件として今と同じに効かせます。ロードマップにあるとおり、replay では gap と同音の差を外した場合の ablation も報告します。"
- C8 2026-12-17: owner ruling at M010 define, the selected option verbatim: "judgment のキーを足す (推奨) — `judgment = margin | marginal` を足します。marginal のとき、threshold_nats と hold は書いてあっても誤りにはせず使わないだけです。今の config.txt はそのまま動きます。設定の要約の行にも judgment を出します。"
- C9 2026-12-17: owner ruling at M010 define, the selected option verbatim: "範囲から外す (推奨) — 対象の部品がもうないので、INTENT の直しとして範囲から外します。理由も記録します。"
- C10 2026-12-17: owner ruling at M010 define, the selected option verbatim: "hash に入れない (推奨) — hash は今のままにして、M008 の報告と --compare で「変換器は変わっていない」と示せるようにします。そうすれば SC2 の基準の側に M008 の報告を使え、測り直しが減ります。"
- C11 2026-12-17: owner ruling at M010 define, the selected option verbatim: "今の stable_k=2 を使う (推奨) — 続く 2 回の判定で、その区切りの表記と境が同じときだけ確定できる、という今ある仕組みを周辺確率の判断に重ねて、replay で 1 点だけ測ります。新しいコードがいちばん少なくて済みます。それで勝ったときだけ既定の候補にします。"
- C12 2026-12-17: owner ruling at M010 define, the selected option verbatim: "古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。"
