---
id: T007
title: english.dat の全語共通の頻度を 5・50・500・5000 から英語の確定の場面と dev の評価で選び、未知語の保留条件を Mitsume に持ち込むか dev で決める
wave: 3
deps: [T006, T005, T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - nix/mitsume.nix
  - crates/mitsume/src/ime.rs
  - crates/mitsume/tests/english_commits.rs
  - crates/mitsume/Cargo.toml
  - Cargo.lock
  - eval/baseline/m008-english-dev-none.txt
  - eval/baseline/m008-english-dev-c5.txt
  - eval/baseline/m008-english-dev-c50.txt
  - eval/baseline/m008-english-dev-c500.txt
  - eval/baseline/m008-english-dev-c5000.txt
  - docs/m008-mitsume.md
---

# T007 — english.dat の全語共通の頻度を 5・50・500・5000 から英語の確定の場面と dev の評価で選び、未知語の保留条件を Mitsume に持ち込むか dev で決める

## Context

INTENT E7 (owner ruling C7 "全語に同じ頻度を付け、値は評価で選ぶ (推奨)"): one uniform count for every SCOWL word, chosen from a few tried values by the English commits (English word + Space, `kyouhatest`) and the evaluation numbers, with the reason recorded in `docs/`. SYNTHESIS § english.dat build and count — selection rule, recorded in `docs/`: among C ∈ {5, 50, 500, 5000} that pass every pinned English commit case (D-Bus English + Space scenes, `kyouhatest` → `今日はtest`, and kana-colliding words such as `made` in Japanese context), take the one with the lowest dev wrong-commit and no AJIMEE or Mozc loss against the same configuration without `english.dat`; ties go to the smallest C; if none passes every case, stop for an owner ruling. § Hold conditions under E4 — `UnknownWord` is carried if the pinned API gives a per-segment signal (T001's `unknown-word signal:` line) and, on the dev split, turning it on does not raise wrong-commit; otherwise dropped. Quality only, no latency (LESSONS 005). Read INTENT.md (E4, E7), `docs/m008-mitsume.md`, docs/evaluation.md (`--adapter`, `--ablation`), `crates/mitsume/src/ime.rs`.

## Approach

- English cases (`crates/mitsume/tests/english_commits.rs`, dev-dependency `fluentim-input` if not yet present): drive `fluentim_input::InputMachine` (default config apart from the Mitsume threshold) with `ImeJudge` judging synchronously, from an `english.dat` given by `FLUENTIM_TEST_MITSUME_IME` (the installed bundle) — cases: `test` + Space after Japanese commits `… test `, `KeyBoard` + Space commits `KeyBoard `, `test` before a period commits `test。`, `kyouhatest` keeps `今日は` Japanese with `test` as typed, and `made` in Japanese context behaves as the harness's both-ways scene (held, `Made` among Ctrl+J candidates when typed `Made`). For the selection, run the same cases for each candidate count (temp bundle dirs with links to the four files plus `.#mitsume-english-dat-c<C>`'s `english.dat`) and record a pass/fail table per count and case in `docs/m008-mitsume.md`.
- Dev runs (quality only, `unshare -rn`, `--latency-passes 0`): for each of none, c5, c50, c500, c5000 run `fluentim-eval --engine mitsume --adapter ime --typing-split dev --ablation [--quality-threads 8 when T001 recorded "differs"] --mitsume-assets <bundle dir with that english.dat, or `.#mitsume-v1-nano` for none>` and save stdout verbatim as `eval/baseline/m008-english-dev-{none,c5,c50,c500,c5000}.txt` (the `english.dat: sha256 …|none` line identifies each). Separate processes may run concurrently (never two engines in one process); expected about 15–20 min each. Record each run's wall time in the Log.
- Apply the selection rule exactly as quoted; record in `docs/m008-mitsume.md` a section with the per-count table (cases, dev wrong-commit, AJIMEE and Mozc against none), the rule, and the exact line `english.dat count: <C>`; set `englishCount = <C>;` in `nix/mitsume.nix`. If no count passes every case, stop with NEEDS-ORCHESTRATOR with the table.
- Unknown-word: if T001 recorded `unknown-word signal: no`, record `unknown_word on Mitsume: dropped` (no signal). Otherwise read the chosen count's dev report: carried when the main pass's wrong-commit rate is ≤ its `unknown_word off` line's; record `unknown_word on Mitsume: carried` or `…: dropped` with both numbers, and set `CARRY_UNKNOWN_WORD` in `crates/mitsume/src/ime.rs` accordingly.
- No threshold, default or harness change here (the sweep is T008); quality numbers of dev only — the test split is not used for any choice (N8 spirit).
- Task-local shape (no other task consumes it): `nix/mitsume.nix` `englishCount` = the chosen count (one of 5, 50, 500, 5000); `.#mitsume-english-dat` and the installed `english.dat` follow it (T002/T003 contracts).
- Task-local shape (no other task consumes it): `fluentim_mitsume::ime::CARRY_UNKNOWN_WORD` set by the E4 dev rule (T005 contract).
- Task-local shape (no other task consumes it): `docs/m008-mitsume.md` lines `english.dat count: <C>` and `unknown_word on Mitsume: carried|dropped`.

## Interface contract

- `nix/mitsume.nix` exports `englishCount` (an integer, the uniform count of the installed `english.dat`) and `englishDat = count: <derivation>` whose output holds exactly `english.dat`; flake packages `mitsume-english-dat` (= `englishDat englishCount`) and `mitsume-english-dat-c5`, `mitsume-english-dat-c50`, `mitsume-english-dat-c500`, `mitsume-english-dat-c5000`, each `$out/english.dat`. The documented rebuild command is `nix build .#mitsume-english-dat --rebuild`.
- `fluentim_mitsume::ime::ImeJudge` (`Send`): `pub fn open(bundle: &std::path::Path, threads: usize) -> anyhow::Result<ImeJudge>`; `impl fluentim_rule::Judge` (`judge`, `draft`, `judge_spelled`); `pub fn take_calls(&mut self) -> u64` (conversions since the last take); `pub fn hasher(&self) -> u64` (running FNV-1a over every conversion, each added with `fluentim_mitsume::judge::hash_call(h, context, reading_converted, &converted)` in call order); `pub fn has_english(&self) -> bool`; `pub fn backend(&self) -> String`. Re-exported as `fluentim_mitsume::ImeJudge`.
- `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime` — whether `SegmentView.unknown` reflects Mitsume's unknown-word signal (`false` ⇒ always `false`).
- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `== mitsume ==` with `--adapter ime` adds `adapter: ime` and `english.dat: sha256 <64 lowercase hex>` | `english.dat: none`.
- `== ablation ==` lines: `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`.

## Intent coverage

- None

## Acceptance criteria

1. (E7) The five dev reports are committed unedited, each identifying its `english.dat` (sha256 of the matching candidate package, or `none`); `docs/m008-mitsume.md` records the per-count case table, the rule, the reason and `english.dat count: <C>`, and `englishCount` in `nix/mitsume.nix` is `<C>`; the installed `english.dat` equals `.#mitsume-english-dat-c<C>`'s.
2. (E5, E7) `crates/mitsume/tests/english_commits.rs` passes with the installed bundle; the D-Bus harness passes.
3. (E4) `docs/m008-mitsume.md` records `unknown_word on Mitsume: carried|dropped` with the dev numbers (or the missing signal), and `CARRY_UNKNOWN_WORD` matches it.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && export FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-mitsume --test english_commits && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && c=$(sed -n 's/^[[:space:]]*englishCount = \([0-9][0-9]*\);.*/\1/p' nix/mitsume.nix) && test -n "$c" && grep -qx "english.dat count: $c" docs/m008-mitsume.md && cmp "$out/share/fluentim/mitsume-v1-nano/english.dat" "$(nix build ".#mitsume-english-dat-c$c" --no-link --print-out-paths)/english.dat" && grep -qx 'english.dat: none' eval/baseline/m008-english-dev-none.txt && for v in 5 50 500 5000; do f=eval/baseline/m008-english-dev-c$v.txt; s=$(sha256sum "$(nix build ".#mitsume-english-dat-c$v" --no-link --print-out-paths)/english.dat" | cut -d' ' -f1) && grep -qx "english.dat: sha256 $s" "$f" || exit 1; done && for v in none c5 c50 c500 c5000; do f=eval/baseline/m008-english-dev-$v.txt; grep -Eq '^args: .*--adapter ime' "$f" && grep -Eq '^args: .*--typing-split dev' "$f" && grep -qx '== ablation ==' "$f" || exit 1; done && grep -Eqx 'unknown_word on Mitsume: (carried|dropped)' docs/m008-mitsume.md && if grep -qx 'unknown_word on Mitsume: carried' docs/m008-mitsume.md; then grep -q 'CARRY_UNKNOWN_WORD: bool = true' crates/mitsume/src/ime.rs; else grep -q 'CARRY_UNKNOWN_WORD: bool = false' crates/mitsume/src/ime.rs; fi
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
