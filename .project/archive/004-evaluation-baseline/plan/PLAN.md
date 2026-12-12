# Plan — fluentim evaluation-baseline (program M001, branch gsd-path/M004)

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall-reduced.txt`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — risk burn-down: typed readings and synchronous replay

Goal: prove that UD Japanese GSD readings can be rebuilt by rule into keystrokes that round-trip through the composer (exclusions counted, hand-checked agreement recorded), and that `InputMachine` + the current `Engine` can be replayed synchronously at every keystroke into a deterministic, byte-identical report from one offline Nix command. If the rebuild agreement is poor or two runs differ because of engine internals, the plan changes before any metric or baseline work (the engine itself may not be changed).
Review depth: full

## Wave 2 — complete report, aarch64 emulation, documentation

Goal: the evaluation command prints every SC1 section (AJIMEE, Mozc, score distributions, resident memory, pinned-thread latency) and can compare a rerun against a recorded report; the same command runs as an aarch64 build under Nix qemu-aarch64 on a fixed reduced subset; the command and the data licences are documented.
Review depth: full

## Wave 3 — measured baseline

Goal: the baseline of the unchanged current engine is measured with the reviewed command (x86_64 xsmall quality + latency, small labelled uncalibrated, fixed reduced subset on x86_64 and on qemu-aarch64) and committed; a rerun reproduces every non-latency number, and the daily IME checks all pass.
Review depth: full

## Surface contract

### evaluation command — T003

Criteria: SC1
Entry: `ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" [--model xsmall|small] [--subset full|reduced|smoke] [--latency-passes N] [--compare <file>]` (the same binary as `nix run .#eval -- …`; `unshare -rn` runs it with networking disabled)
States: empty — `--data`/`--assets` pointing at a directory without the pinned files prints one stderr line naming the missing file and exits 1, with nothing on stdout; loading — progress lines only on stderr while corpora load and the replay runs, stdout stays the report alone; error — an unknown option prints usage on stderr and exits 2, a `--compare` mismatch prints the differing lines and exits 1; success — stdout holds `== header ==` (tool, commit, machine, isa, feature path, emulation, model, seed, subset, args), `== data ==`, `== typing ==`, `== conversion ==`, `== distributions ==`, `== memory ==` and, unless `--latency-passes 0`, a final `== latency ==`; a second run prints the same bytes up to `== latency ==`.
Walkthrough:
1. Build `.#eval` and run `unshare -rn "$ev/bin/fluentim-eval" --subset reduced > r1.txt`, then again into `r2.txt`.
2. Read the header of `r1.txt`: machine, ISA, CPU feature path, model and commit are named; no timestamp or path appears.
3. Check that the body shows wrong-commit rate, hold rate, keystrokes until flush, AJIMEE exact match and MinCER, Mozc regression accuracy, margin and homophone-gap summaries, with latency p50/p95 (passes and threads named) and peak resident memory only in the final `== latency ==` section.
4. `diff <(sed '/^== latency ==$/,$d' r1.txt) <(sed '/^== latency ==$/,$d' r2.txt)` prints nothing; `unshare -rn "$ev/bin/fluentim-eval" --compare r1.txt` prints `compare: identical`.
5. Run `unshare -rn "$ev/bin/fluentim-eval" --bogus` and `… --data /nonexistent`: usage with exit 2, one-line error with exit 1.

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T003 | AC1 |
| SC2 | T001 | AC1 |
| SC3 | T005 | AC1 |
| SC4 | T005 | AC4 |
| SC5 | T005 | AC5 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T003 | crates/eval/tests/report_determinism.rs |
| E5 | T001 | crates/eval/tests/keystrokes.rs |

## Dependency notes

- T002 → T001: T002 consumes `fluentim_eval::corpus::TypedLine` / `typing_lines`, the CLI parser and the report writer (header + `== data ==`) defined in T001's Interface contract, and extends files T001 creates (`crates/eval/src/{lib,main,cli,report}.rs`, `crates/eval/Cargo.toml`, `Cargo.lock`). A reviewer sees T002's diff add the `== typing ==` section to the report T001 landed.
- T003 → T002: T003 extends `replay.rs`/`typing.rs`/`report.rs` from T002 (file overlap) and needs the replay's per-judgment `Response`s to build the margin/homophone-gap distributions and to time judgments in the latency pass.
- T004 → T001: T004 edits files T001 creates (`crates/eval/src/subset.rs`, `nix/eval.nix`, `flake.nix`) and adds the `eval-aarch64` output beside T001's `eval`.
- T004 → T002: prerequisite effect — the reduced subset is sized by timing the landed typing replay under qemu-aarch64; T004's Verify greps the `== typing ==` section of the emulated run, which exists only after T002.
- T003 ∥ T004 in wave 2: disjoint files (T003 never touches `subset.rs`, `nix/` or `flake.nix`; T004 never touches the report, replay, conversion, latency or docs files). T003 documents `nix run .#eval-aarch64` from the shared Interface contract, not from T004's code.
- T005 → T003: the baseline needs the complete report and `--compare`, and T005 edits `docs/evaluation.md` created by T003.
- T005 → T004: the aarch64 baseline needs `.#eval-aarch64` and the final reduced-subset sizes.
- Interpretation flagged for plan approval (SC4): `crates/cli/src/ajimee.rs` (sweet-cli `eval-ajimee`) already parses an AJIMEE JSON file given on its command line; deleting sweet-cli is vetoed in this milestone (INTENT Scope: out). This plan reads SC4's "Evaluation data JSON is read only inside the evaluation crate" as: the pinned evaluation data (the `eval-data` store paths) are wired only to `crates/eval`, and no product crate (`crates/fcitx5`, `crates/input`, `crates/rule`) reads JSON (check-privacy check 3c). sweet-cli's existing user-path reader stays until M002 deletes it.
