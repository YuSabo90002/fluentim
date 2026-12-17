# Synthesis — M010 marginal-cutoff (calibrated per-depth marginal cut-off judgment)

<!-- Milestone mode: Settled-only, written by /gsd-path-plan from the program
     SYNTHESIS.md, CHARTER.md (with Corrections through 2026-12-17), ROADMAP.md
     M010 and INTENT.md (approved 2026-12-17). No new decisions; research and
     decide were skipped because M010 lists no open questions. -->

## Settled

- Program authority — CHARTER.md Corrections 2026-12-12 (aarch64 removed), 2026-12-13 (model training moved to a separate repository), 2026-12-14, 2026-12-15, 2026-12-16 (Mitsume embedded in the IME) and 2026-12-17 outrank program SYNTHESIS.md where they conflict; the program decisions written for zenz and the own runtime apply to Mitsume through those corrections (CHARTER.md § Corrections)
- Hardware — CPU only, x86_64-linux only (CHARTER.md § Corrections 2026-12-12)
- External inference libraries — vetoed except the pinned mitsume-engine (mitsume-core, mitsume-ggml with its ggml); `scripts/check-inference-libs.sh` stays the check (CHARTER.md § Corrections 2026-12-15, 2026-12-16)
- Judgment form — segment i may flush when its calibrated statistic exceeds ρ_d, d = typed segments to its right, replacing `threshold_nats` plus fixed `hold`; LocalAgreement evaluated as an optional extra condition; unknown-word and reselection holds stay; the homophone gap kept or dropped by ablation; the margin judgment stays selectable until the new one is shown not worse (program SYNTHESIS.md § Cut-off judgment formulation; ROADMAP.md M010 Scope in)
- Statistic — the M006 prototype's per-segment marginal (candidate-0 segment matched to the pruned-DAG edge with equal start, end and surface; unmatched → 0 and counted) read from Mitsume's `fused_marginals`, falling back to `attn_marginal` with the source recorded; `attn_marginal` also shown on the curves; Monte Carlo marginalisation out (ROADMAP.md M010 Scope in/out; INTENT.md SC1, E2, E3, C1)
- Calibration — labels from the replay (a flush is correct when its committed text stays a gold prefix); monotone per-depth fit on the UD GSD train subset — a seeded 1000-line sample of typable train lines; ρ_d chosen on dev as the lowest hold rate whose dev wrong-commit rate is not above the margin judgment's; reported on test only; selection, command, fitted parameters and curve committed; rerun reproduces byte for byte (program SYNTHESIS.md § Cut-off calibration; INTENT.md SC3, E6–E9, C2, C3, C6; CHARTER.md program SC4)
- Depth buckets — 0, 1, 2, ≥3, depth counted as today (`Counting::Eng`) (INTENT.md E7, C3)
- Evaluation corpus — UD Japanese GSD pinned at `33e7310b…`; AJIMEE reported relatively (program SYNTHESIS.md § Evaluation leakage, § evaluation data)
- Comparison — "better" is the M006 rule W(H) at the margin default's test hold rate, ties to the margin judgment; the default switch requires `verdict: pass` from the same-machine `--default-check` with zero tolerance (INTENT.md SC1, SC2, E1, E5, E13, N5)
- Converter unchanged — fused marginals stay out of `result hash`; `--compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical`; `eval/baseline/m008-mitsume.txt` is the previous report (INTENT.md SC2, E4, N2, C10)
- Measurement — no committed report under `eval/baseline/` is edited or re-measured; new reports are new files; latency only on a quiet host after explicit owner confirmation (LESSONS 005); quality-only runs use `--latency-passes 0` (INTENT.md Constraints)
- Holds kept — the homophone hold (`strong_nats`), the forced hold of a trailing English spelling and the always-met decided spans apply unchanged under both judgments; ablation of the gap and homophone gap reported on the replay (INTENT.md E12, C7)
- LocalAgreement — the existing `stable_k = 2` overlaid on the marginal judgment, one replay point (INTENT.md C11)
- Configuration — `judgment = margin | marginal` in `config.txt`; under `marginal`, `threshold_nats` and `hold` are accepted and unused without warning; the summary line shows `judgment` (INTENT.md SC4, E10, E11, N4, C8)
- Scope out — judge memo and slot caps (component deleted in M008) (INTENT.md C9)
- Outcome record — `docs/` records curves, dev selection, test comparison and the default decision; a negative or mixed result keeps the margin judgment default (INTENT.md SC5, E13)
- Cost — heavy runs once: coders do not run the full Verify locally; the calibration rerun is the calibration task's isolated Verify; the project Verify cites recorded results and does not rerun calibration, sweeps or curves (INTENT.md Constraints, SC3)
- Privacy — task Verifies use `CHECK_PRIVACY_SCOPE=generated`; the strict tree check runs in the project Verify (program SYNTHESIS.md § Settled Privacy; LESSONS 001, 006)
- Docs — DOCS-AUDIT fix-doc #2, #3, #4, #6, #7; #1, #5, #8 accept-drift (INTENT.md C12)
- Integration — `direct` onto `main` of github.com/YuSabo90002/fluentim (CHARTER.md § Constraints)

## For the planner

- **Walking skeleton**: prove `fused_marginals` is populated on the `GgmlRuntime::convert` path fluentim uses (LESSONS 008), carry the per-segment statistic through `Converted`/`SegmentView` outside `result hash`, add per-depth ρ_d to the shared rule layer, and get the replay to emit per-(segment, depth) correct/wrong labels and IME-adapter curves; then calibrate (train fit, dev choice), measure on test, decide the default, and wire the `judgment` key into the IME and harness.
- **Wave-1 blockers**: `fused_marginals` availability (fallback to `attn_marginal` recorded); `--compare eval/baseline/m008-mitsume-reduced.txt` must stay identical after the plumbing; the rule-layer change must leave the margin judgment byte-identical.
- **Pitfalls → tasks**: the calibration task sits after the replay and rule code is final so ρ_d is not recomputed; changing the default touches `dbus_harness.py` (default summary line, hold scenes), `config_txt.rs` (pinned defaults) and the eval's IME defaults — grep them at plan time (LESSONS 005); M006 measured `attn_marginal` worse than the gap — plan the negative-outcome path (SC5) as a first-class end; a latency session needs the owner's quiet-host confirmation and is needed only if the default changes.
