# Synthesis

<!-- Milestone scope (Lane: milestone): Settled-only, derived from the program .project/SYNTHESIS.md, CHARTER.md and ROADMAP.md entry M001 evaluation-baseline. No new decisions. -->

## Settled

- Evaluation corpora — UD Japanese GSD (commit 33e7310b…, CC BY-SA 4.0) for the typing replay with readings rebuilt from UniDic fields; AJIMEE-Bench, Mozc quality_regression_test TSVs and the ITA corpus as pinned in the program decision (.project/SYNTHESIS.md § Evaluation corpus set)
- AJIMEE-Bench — `JWTD_v2/v1/evaluation_items.json` at azooKey/AJIMEE-Bench commit 401666cd…, sha256 e9eb668f…, Nix fixed-output fetch, JSON read only in the evaluation crate, CC BY-SA 3.0 attribution in docs (.project/SYNTHESIS.md § AJIMEE-Bench pinning)
- Harness — new fluentim-owned evaluation crate driving `InputMachine` plus a `Judge` exactly as the IME (`detect: false`, `cut: Some(reading.len())`), synchronous judgment per keystroke, wrong-commit = flushed text not a prefix of the gold sentence; latency in a separate pinned-thread pass (.project/SYNTHESIS.md § Evaluation harness and baseline recording)
- Baseline per ISA — x86_64 quality+latency (xsmall; small labelled uncalibrated) and aarch64 quality under Nix qemu-aarch64; cross-ISA identity is required only of the own engine (.project/SYNTHESIS.md § Cross-ISA identity requirement scope, § aarch64 test environment; user rulings 2026-12-11)
- Evaluation leakage — AJIMEE and UD GSD may overlap zenz training data; numbers are reported relatively, not as absolute accuracy (.project/SYNTHESIS.md § Evaluation leakage)
- Engine untouched — no change to sweet-engine, sweet-zenz, the judge or the frontend in this milestone (ROADMAP.md M001 Scope: out; INTENT.md N3)
- Privacy — no tracked `*.jsonl`, tracked `*.tsv` only via the allowlist, JSON readers outside crates/fcitx5, crates/input, crates/rule; strict `check-privacy.sh` in Verify when touching it (.project/SYNTHESIS.md § Settled Privacy; .project/LESSONS.md)
- Own code — evaluation and keystroke generator are fluentim-authored; nothing copied from sweet-ime or sweet-cli (CHARTER.md success criterion 1)

## For the planner

- **Wave-1 blockers**: the UD GSD typed-reading rebuild (round-trip through the composer plus a hand-checked sample with its agreement rate) and a synchronous replay over `InputMachine` + the current `Engine` — every later number depends on them.
- **Walking skeleton**: one documented Nix command that uses the pinned data and zenz weights, turns a handful of ITA sentences into romaji keystrokes, replays them through `InputMachine` with the current `Engine`, and prints a deterministic report (wrong-commit, hold, keystrokes until flush, AJIMEE accuracy; latency in its own section) byte-identical on a second run.
- **Pitfalls → tasks**: ISA-dependent scores → report header records ISA, CPU feature path, model, commit, and one baseline per ISA; worker timing → judge synchronously, latency in a separate pass; qemu slowness → fixed named subset also measured on x86_64; uncalibrated small → label it; tsv allowlist / JSON placement → evaluation crate only, strict privacy check in Verify; floating output → fixed decimals and iteration order (held-out E1).
