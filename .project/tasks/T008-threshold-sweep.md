---
id: T008
title: 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする
wave: 3
deps: [T007, T006]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - eval/baseline/m008-previous-dev.txt
  - eval/baseline/m008-mitsume-dev-sweep.txt
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - docs/m008-mitsume.md
  - docs/evaluation.md
---

# T008 — 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする

## Context

SC6: the re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly. E9 (owner ruling C5 "開発分割で1コマンドの格子探索 (推奨)"): one documented command searches a grid of threshold values on the dev split only, applies a written selection rule and prints the chosen values; rerunning it reproduces the committed sweep output byte for byte; the test split is used only for the final report. N8: no threshold picked on the test split, no committed value the sweep did not print. SYNTHESIS § Threshold re-fit: the rule reads the previous default's dev hold rate from a committed previous-default dev report (fresh, quality only, produced before deletion, so the sweep reproduces after the zenz path is gone); the stdout is committed verbatim (no hand-copied summary); the IME and eval Mitsume defaults are set to the printed value; SYNTHESIS's "`strong_nats` is not swept (dropped, E4)" is superseded by the owner ruling of 2026-12-16 (verbatim: "同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。E4 の「継ぐか落とすかを測って報告」の範囲内で、意図（INTENT）は変えません。計画と判断の文書の「同音は落とす」を「継ぐ」に直し、strong_nats も合わせ直しの対象に入れます。"): the one sweep command covers `threshold_nats` × `strong_nats` (T006 rule, INTENT Scope in "Re-fitting `threshold_nats` / `strong_nats` … by one committed dev-split sweep command"); runs after the final adapter and the unknown-word decision (T007), before E1 (T009). Quality only, no latency (LESSONS 005).

## Approach

- Previous-default dev reference: `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --typing-split dev --latency-passes 0` (the IME's previous default: sweet-engine + zenz-v3.1-xsmall, 2.7 / 1.39, hold 3, all conditions on) with `.#eval` built from this task's tree; stdout verbatim → `eval/baseline/m008-previous-dev.txt` (about 20 min).
- Sweep: `unshare -rn "$ev/bin/fluentim-eval" --sweep --reference eval/baseline/m008-previous-dev.txt --engine mitsume --adapter ime --typing-split dev` (plus `--quality-threads 8` only when `docs/m008-mitsume.md` records `quality threads 1 vs 8 (reduced result hash): differs`) on the final configuration (`CARRY_UNKNOWN_WORD` as T007 set it; the installed `english.dat` is unused by the IME, INTENT C9); stdout verbatim → `eval/baseline/m008-mitsume-dev-sweep.txt` (about 15–20 min). Run it a second time and `cmp` before committing; record both wall times in the Log. If `chosen: none`, stop with NEEDS-ORCHESTRATOR with the output.
- Set `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` in `crates/fcitx5/src/config.rs` to the printed choice (the eval's `--adapter ime` defaults read these constants, T006). Add a test in `crates/fcitx5/tests/config_txt.rs` that reads `eval/baseline/m008-mitsume-dev-sweep.txt` (path relative to the crate manifest) and asserts its `chosen: threshold-nats <x> strong-nats <y>` equals (`MITSUME_THRESHOLD_NATS`, `MITSUME_STRONG_NATS`); update any assertion pinning the old 2.0 / provisional 1.39 Mitsume values in `config_txt.rs` and `crates/fcitx5/tests/dbus_harness.py` (the `converter = mitsume` scenes' config line). If the harness's Mitsume English + Space scene (29) fails at the chosen values, stop with NEEDS-ORCHESTRATOR quoting the sweep's chosen line and the failing check; never hand-pick a value the sweep did not print (N8).
- `strong_nats`: swept and chosen with `threshold_nats` (owner ruling 2026-12-16); it feeds only the homophone condition, which the Mitsume path carries on the last segment (T005).
- `docs/m008-mitsume.md`: a section with the documented sweep command (exactly the `command:` line's arguments), the rule, the reference file and how it was produced, the chosen values, and that `strong_nats` is swept with `threshold_nats` (the owner ruling quoted). `docs/evaluation.md`: list the two new baseline files and how to reproduce the sweep (`a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && fluentim-eval $a | cmp - eval/baseline/m008-mitsume-dev-sweep.txt`).
- Do not change `hold` (3), the zenz defaults (2.7 / 1.39) or the default converter.

## Interface contract

- `eval/baseline/m008-mitsume-dev-sweep.txt`: the verbatim `--sweep` stdout (T006 contract format); its first line `command: fluentim-eval <args>` is the documented sweep command; re-running it reproduces the file byte for byte.
- `eval/baseline/m008-previous-dev.txt`: verbatim previous-default dev quality report (`--engine zenz --typing-split dev --latency-passes 0`).
- `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `sweet_fcitx5::MITSUME_STRONG_NATS` = the values of the sweep's `chosen: threshold-nats <x> strong-nats <y>` line.
- `pub const MITSUME_STRONG_NATS: f64` in `sweet_fcitx5::config`, re-exported at the crate root (`sweet_fcitx5::MITSUME_STRONG_NATS`; provisional `1.39` until T008 sets the sweep's choice): with `converter = mitsume` and no `strong_nats` line, the rule's `strong_nats` is `MITSUME_STRONG_NATS`.
- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `--sweep` stdout: first line `command: fluentim-eval <args>` (re-running `fluentim-eval <args>` reproduces the whole stdout), then `rule: …`, `reference …`, the grid lines `threshold-nats <x> strong-nats <y>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, feasible: yes|no` (every pair of `GAP_GRID` × `STRONG_GRID`, threshold ascending, then strong ascending), last line `chosen: threshold-nats <x> strong-nats <y> (dev hold rate <h>% <= reference dev hold rate <r>%)`.

## Intent coverage

- SC6

## Acceptance criteria

1. (SC6, E9, N8) `eval/baseline/m008-mitsume-dev-sweep.txt` is the unedited stdout of the documented dev-only sweep, whose reference is the committed `eval/baseline/m008-previous-dev.txt`; re-running the command in its `command:` line reproduces it byte for byte; `MITSUME_THRESHOLD_NATS` and `MITSUME_STRONG_NATS` equal its `chosen:` values (asserted by `crates/fcitx5/tests/config_txt.rs`).
2. `docs/m008-mitsume.md` documents the command, rule, reference and choice, and records `strong_nats` as swept with `threshold_nats` (owner ruling 2026-12-16); the D-Bus harness passes, including the Mitsume English + Space scene (29).

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-fcitx5 --test config_txt && r=eval/baseline/m008-previous-dev.txt && grep -qx 'model: zenz-v3.1-xsmall' "$r" && grep -Eq '^args: .*--typing-split dev' "$r" && grep -Eq '^args: .*--latency-passes 0' "$r" && ! grep -qx '== latency ==' "$r" && s=eval/baseline/m008-mitsume-dev-sweep.txt && a=$(sed -n '1s/^command: fluentim-eval //p' "$s") && test -n "$a" && printf '%s\n' "$a" | grep -qF -- "--reference $r" && printf '%s\n' "$a" | grep -qF -- '--typing-split dev' && grep -Eq '^chosen: threshold-nats [0-9.]+ strong-nats [0-9.]+ ' "$s" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" "$s" && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -qF 'm008-mitsume-dev-sweep.txt' docs/m008-mitsume.md && grep -q 'strong_nats' docs/m008-mitsume.md && grep -qF 'm008-mitsume-dev-sweep.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): references to T007's `english.dat` count removed (C9); T008 → T007 now waits only for the unknown-word decision.
- 2026-12-16 — planner (build repair after the homophone ruling): `strong_nats` is now swept with `threshold_nats` in the same command (T006 `GAP_GRID` × `STRONG_GRID`, written rule) and `MITSUME_STRONG_NATS` is set to the printed choice; "strong_nats not swept/dropped" removed; AC/Verify follow.
