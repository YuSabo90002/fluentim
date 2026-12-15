# Synthesis — M006 prefix-cutoff (Mitsume measurement and cut-off core)

<!-- Milestone mode: Settled-only, written by /gsd-path-plan from the program
     SYNTHESIS.md, CHARTER.md (with Corrections) and ROADMAP.md M006. No new
     decisions; research and decide were skipped because M006 lists no open
     questions. -->

## Settled

- Program authority — CHARTER.md Corrections 2026-12-12 (aarch64 removed), 2026-12-13, 2026-12-14 and 2026-12-15 (Mitsume adopted; evaluation-only veto exception) outrank program SYNTHESIS.md; its "Candidate source", "Dictionary structure and compiler", zenz-specific "Cut-off judgment formulation"/"Cut-off calibration" parts and "Replacement order" are superseded where they conflict (CHARTER.md § Corrections 2026-12-15)
- Hardware — CPU only, x86_64-linux only; no aarch64 build, run or check (CHARTER.md § Corrections 2026-12-12)
- External inference libraries — vetoed for the IME, the C ABI and every installed path; the pinned mitsume-engine with its ggml is allowed only inside the evaluation crate/command (CHARTER.md § Corrections 2026-12-15; INTENT.md C1)
- No default switch — the IME converter (sweet-engine `Converter`), scorer (own runtime int8, zenz-v3.1-xsmall), thresholds 2.7 / 1.39 and `hold = 3` stay as shipped in M005 (ROADMAP.md M006 Scope out; INTENT.md Scope out)
- Evaluation data — UD Japanese GSD (replay; dev for threshold choice, test for reported numbers), AJIMEE-Bench, Mozc regression TSVs, ITA smoke; pinned Nix fixed-output fetches; never the user's input log or a network service at run time (program SYNTHESIS.md § Evaluation corpus set, § AJIMEE-Bench pinning; CHARTER.md § Full scope: out)
- Evaluation harness — fluentim-eval drives `InputMachine` + `Engine` synchronously; latency is a separate pinned-thread pass; OS-measured quantities (latency, RSS) live in measured sections exempt from repeat identity (program SYNTHESIS.md § Evaluation harness and baseline recording; LESSONS.md 004)
- Mitsume pinning — mitsume-engine (with ggml), mitsume-v1-nano weights and the engine's data files are pinned by commit and hash through Nix; Apache-2.0 engine and weights, Mozc BSD-3-Clause and Unicode License v3 embedded tables, ggml MIT attributed with the evaluation command (ROADMAP.md M006 Scope in; owner memo /home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md § 3)
- Mitsume replay operating point — Mitsume candidates and segmentation, top-1/top-2 segment score gap with `hold = 3`, gap threshold chosen on UD GSD dev for hold rate not higher than zenz-v3.1-xsmall's dev hold rate, reported on test (INTENT.md E3, C3)
- Determinism — Mitsume's quality pass at 1 thread, byte-identical on a repeat run; latency pass at the same thread count as zenz (INTENT.md E1, C4)
- "Not worse" — zero tolerance at report precision, verdict informs M008 only (INTENT.md E4, C5)
- Marginal prototype — per-segment confidence from `attn_marginal` matched by (start, end, surface) in Unicode scalar indices; unmatched segments get confidence 0 and are counted (INTENT.md E5, E6); compared with the top-1/top-2 gap and today's margin as risk-coverage curves (ROADMAP.md M006 SC3)
- Hold sweep — `hold` = 1, 2, 3 at 2.7 / 1.39 on UD GSD test, current engine (INTENT.md E7)
- Latency — measured only after an explicit owner quiet-host confirmation (LESSONS.md 005; INTENT.md Constraints)
- Privacy and provenance — `scripts/check-privacy.sh` and `scripts/check-provenance.sh` keep passing; JSON readers stay outside `crates/fcitx5`, `crates/input`, `crates/rule` (program SYNTHESIS.md § Settled Privacy)
- Integration — `direct` onto `main` of github.com/YuSabo90002/fluentim (CHARTER.md § Constraints)

## For the planner

- **Walking skeleton**: the evaluation command builds the pinned mitsume-engine inside fluentim-eval only, converts a handful of ITA/AJIMEE readings with mitsume-v1-nano offline, and prints a deterministic Mitsume section next to the zenz one; the IME closure is proven free of mitsume/ggml from the first wave.
- **Wave-1 blockers**: how mitsume-engine is consumed (Rust crate or C API, Nix build of ggml, whether `attn_marginal` and segment-candidate scores are reachable from the public API) and whether a 1-thread run is byte-identical — every later measurement depends on these.
- **Pitfalls → tasks**: Cargo.lock-wide "no ggml" checks from M005 must be re-scoped to the IME crate's dependency tree (LESSONS 005 grep rule); a default flip is out of scope, so tests pinning defaults should not change; deleting aarch64 baseline files requires grepping scripts/allowlists and docs for those paths (LESSONS 005); latency task gated on owner quiet-host confirmation.
