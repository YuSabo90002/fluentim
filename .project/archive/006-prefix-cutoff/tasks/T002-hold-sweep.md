---
id: T002
title: 固定の hold の規則を測る — 評価コマンドに --hold、今の変換器で hold = 1・2・3 を 2.7 / 1.39 で再生し、流れ方をどれだけ決めているかを報告に書く
wave: 1
deps: []
status: done
agent: build_T002
base: 61887d2f61c7edc7415b34b54dec470c6daac809
worktree: null
task_branch: null
files:
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/tests/hold_sweep.rs
  - eval/baseline/own-x86_64-xsmall-hold1.txt
  - eval/baseline/own-x86_64-xsmall-hold2.txt
  - eval/baseline/own-x86_64-xsmall-hold-sweep.txt
  - docs/evaluation.md
  - docs/m006-mitsume.md
---

# T002 — 固定の hold の規則を測る — 評価コマンドに --hold、今の変換器で hold = 1・2・3 を 2.7 / 1.39 で再生し、流れ方をどれだけ決めているかを報告に書く

## Context

The implicit flush (`fluentim_rule::flush_count`, `crates/rule/src/rule.rs`) flushes a leading segment only when it has no hold reason (margin ≥ `threshold_nats`, …) and at least `hold` decided input segments lie to its right; the IME's `hold` is 3 (`sweet_fcitx5::Settings::default()`, `crates/fcitx5/src/config.rs`). M005's threshold sweep moved the hold rate only from 73.44 % to 71.31 % between 3.0 and 2.5 (`eval/baseline/own-x86_64-xsmall-test-sweep.txt`), which suggests the fixed rule, not the probability, drives flushing (owner memo § 4). INTENT SC4/E7: the evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for exactly `hold` = 1, 2 and 3, at thresholds 2.7 / 1.39, on the UD GSD test split, current engine (zenz-v3.1-xsmall, own runtime int8), and the committed report states how much the fixed rule drives flushing. N6: the IME's `hold` is not changed. This task needs nothing from Mitsume and runs beside T001.

## Approach

- Add `--hold <h>` to `fluentim-eval` (`crates/eval/src/cli.rs`): accepted values are those `fluentim_rule::check_hold` accepts (1..=4); default the IME's `Settings::default().input.rule.hold` (3); `Options::input_config()` sets `cfg.rule.hold`. It applies to the typing replay and the latency passes (AJIMEE and Mozc are single judgments; `hold` does not change them).
- Keep every committed report comparable: `args:` gains ` --hold <h>` only when `h != 3`, so every existing report's `args:` is unchanged; `--compare` treats a recorded `args:` without `--hold` as `--hold 3` (`crates/eval/src/compare.rs` prepends the recorded defaults the way it already does for the thresholds). `crates/eval/tests/report_determinism.rs` must keep passing unchanged (it pins the default `args:` ending).
- Measure on the full subset, test split, latency passes 0, at the IME defaults (2.7 / 1.39), with networking disabled: `--hold 1` → `eval/baseline/own-x86_64-xsmall-hold1.txt`, `--hold 2` → `eval/baseline/own-x86_64-xsmall-hold2.txt` (stdout, unedited). The `hold = 3` point is the quality part of the committed M005 report `eval/baseline/own-x86_64-xsmall.txt` (same args apart from latency passes), reused as recorded — owner correction (verbatim, 2026-12-15): "zenz は記録を流用、測り直しは最小限で". Do not rerun the full zenz report: the reuse is exact because `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` stays identical (the zenz path is unchanged); say in the sweep file that the hold 3 row is copied from that committed file. Do not rerun the committed hold 1/hold 2 full reports to check them either: their check is a reduced `--hold 1` run whose `args:` carries the suffix. No latency is measured here.
- `eval/baseline/own-x86_64-xsmall-hold-sweep.txt`: one line per hold value in the style of `own-x86_64-xsmall-test-sweep.txt` — `hold <h> threshold_nats 2.7 strong_nats 1.39: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <m>, p50 <a>, p95 <b>, implicit flushes <n>, source <report file>` — numbers copied from the reports exactly as printed.
- Create `docs/m006-mitsume.md` (Japanese, like the other docs; it becomes the M006 outcome report that T005 and T006 extend). Write its `hold` section: the three rows, the source of each number (measured by the command, file name), and a plain statement of how much the fixed rule drives flushing — for example how the hold rate and keystrokes until flush move from hold 3 to 1 compared with the 3.0 → 2.5 threshold sweep, and what that costs in wrong commits. State only what the numbers show. Do not mention aarch64 or qemu anywhere in `docs/` (SC7).
- `docs/evaluation.md`: document `--hold` (option table, `args:` rule, `--compare` default) and the three new baseline files. Leave its existing aarch64 text alone (T004 removes it).

## Interface contract

- `fluentim-eval --hold <h>`: `h` in 1..=4 (`fluentim_rule::check_hold`), default the IME's `hold` (3); sets `InputConfig.rule.hold` for the typing replay and the latency passes. The canonical `args:` is the M005 form with ` --hold <h>` appended after the threshold part (after `--strong-nats <y>` when present, else after `--activations <a>`) and before ` --typing-split dev`, only when `h != 3`. `--compare` reruns a recorded `args:` without `--hold` as `--hold 3`.

## Intent coverage

- SC4

## Acceptance criteria

1. (SC4, E7) `eval/baseline/own-x86_64-xsmall-hold1.txt` and `own-x86_64-xsmall-hold2.txt` are unedited full-subset UD GSD test reports of the current engine whose `args:` end with `--threshold-nats 2.7 --strong-nats 1.39 --hold 1` and `… --hold 2`, each with `wrong-commit rate:`, `hold rate:` and `keystrokes until flush:` lines; `own-x86_64-xsmall-hold-sweep.txt` lists hold 1, 2 and 3 with those three metrics copied exactly; `docs/m006-mitsume.md` states, from these numbers, how much the fixed `hold` rule drives flushing.
2. `--hold 0` and `--hold 5` are usage errors (exit 2); without `--hold`, reports are byte-identical to before (`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` prints `compare: identical`) and `crates/eval/tests/report_determinism.rs` passes unchanged.
3. `crates/eval/tests/hold_sweep.rs` pins the option: parsing, default from `Settings::default()`, the `args:` suffix rule, `--compare`'s `--hold 3` default for a recorded `args:` without it, and that `input_config()` carries the hold value.
4. `docs/evaluation.md` documents `--hold` and the new files; no IME default, `RuleConfig::default()` or config.txt key changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/hold_sweep.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test hold_sweep --test report_determinism && ev=$(nix build .#eval --no-link --print-out-paths) && grep -Eq '^args: .* --threshold-nats 2\.7 --strong-nats 1\.39 --hold 1$' eval/baseline/own-x86_64-xsmall-hold1.txt && grep -Eq '^args: .* --threshold-nats 2\.7 --strong-nats 1\.39 --hold 2$' eval/baseline/own-x86_64-xsmall-hold2.txt && grep -qx 'subset: full' eval/baseline/own-x86_64-xsmall-hold1.txt && for h in 1 2 3; do grep -Eq "^hold $h threshold_nats 2\.7 strong_nats 1\.39: wrong-commit rate [0-9.]+%, hold rate [0-9.]+%, keystrokes until flush mean [0-9.]+" eval/baseline/own-x86_64-xsmall-hold-sweep.txt || exit 1; done && for f in 1 2; do w=$(grep -E '^wrong-commit rate: ' eval/baseline/own-x86_64-xsmall-hold$f.txt | sed 's/^wrong-commit rate: //') && grep -Eq "^hold $f .*wrong-commit rate $w," eval/baseline/own-x86_64-xsmall-hold-sweep.txt || exit 1; done && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 --hold 1 > "$t/h1.txt" && grep -Eq '^args: .* --threshold-nats 2\.7 --strong-nats 1\.39 --hold 1$' "$t/h1.txt" && grep -q '^hold rate: ' "$t/h1.txt" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && { "$ev/bin/fluentim-eval" --hold 0 >/dev/null 2>&1; test $? -eq 2; } && grep -qF -- '--hold' docs/evaluation.md && grep -qF 'own-x86_64-xsmall-hold-sweep.txt' docs/m006-mitsume.md && grep -q 'hold' docs/m006-mitsume.md && ! grep -qiE 'aarch64|qemu' docs/m006-mitsume.md
```

Heavy: yes

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — revised by planner for the owner correction "zenz は記録を流用、測り直しは最小限で": hold 3 row copied from the committed M005 `own-x86_64-xsmall.txt` without a fresh full `--compare`; Verify no longer reruns the full hold 1 report (reduced `--hold 1` args check instead). The only full zenz runs here are hold 1 and hold 2.
- 2026-12-15 — build_T002: implemented `--hold <h>` (cli.rs: `Options.hold`, `RECORDED_HOLD = 3`, `ime_hold()`, parse via `fluentim_rule::check_hold` → usage error exit 2 for 0/5, `canonical_args` appends ` --hold <h>` after the threshold part and before ` --typing-split dev` only when h != 3, `input_config()` sets `cfg.rule.hold`); compare.rs prepends `--hold 3` to recorded args. New test crates/eval/tests/hold_sweep.rs (5 tests). Full test-split reports measured offline (`unshare -rn`, `--subset full --latency-passes 0 --hold 1|2`, stdout unedited) → own-x86_64-xsmall-hold1.txt (wrong-commit 7.02%, hold 61.76%, KUF mean 16.911), hold2.txt (7.24%, 67.91%, 25.565); hold 3 row copied from committed own-x86_64-xsmall.txt (6.83%, 72.62%, 34.425), not re-measured. Conversion sections of hold1/hold2 identical to own-x86_64-xsmall.txt. `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`. docs/evaluation.md documents `--hold`, args rule, compare default, the three files; docs/m006-mitsume.md created with the hold section. No latency measured. Coder Verify (dispatch_driver verify): pass, exit 0.
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
