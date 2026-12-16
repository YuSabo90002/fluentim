---
id: T009
title: 静かな機械で前の既定と Mitsume の最終の構成を同じ引数で続けて測り、ファイルだけを読む --default-check の判定と、持ち込んだもの・捨てたものとその効果の一覧を記録する
wave: 4
deps: [T008, T006]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/eval/src/default_check.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/main.rs
  - crates/eval/src/lib.rs
  - crates/eval/tests/default_check.rs
  - eval/baseline/m008-previous.txt
  - eval/baseline/m008-mitsume.txt
  - eval/baseline/m008-default-check.txt
  - docs/evaluation.md
  - docs/m008-mitsume.md
---

# T009 — 静かな機械で前の既定と Mitsume の最終の構成を同じ引数で続けて測り、ファイルだけを読む --default-check の判定と、持ち込んだもの・捨てたものとその効果の一覧を記録する

## Context

SC1: the evaluation command's comparison on the same machine shows Mitsume as default with wrong-commit rate not higher, AJIMEE accuracy not lower and judgment latency p95 not higher than the previous default and the recorded baseline, with hold rate, keystrokes until flush, Mozc regression accuracy and resident memory reported. SC2: the evaluation command reports the conversion-context judgment's accuracy on the context-bearing items not lower than the previous default's, and lists every sweet-engine lattice extra and dropped table as carried by Mitsume or dropped with its measured effect. E1 (owner ruling C3 "消す前に測って報告を残す (推奨)"): the previous default (sweet-engine + zenz, current thresholds) and the Mitsume default are measured back to back with the same arguments on the owner's quiet host after an explicit owner confirmation (LESSONS 005), and both reports are committed before the old path is deleted; later comparisons only read those reports. E2: zero tolerance at the printed two decimals against both the E1 previous-default report and `eval/baseline/x86_64-xsmall.txt` (M004). E3: context-bearing = AJIMEE items with non-empty `context_text`, exact match, not lower, zero tolerance. E4 (owner ruling C4): the homophone, disagreement, unknown-word and reselected hold conditions and `strong_nats` are each listed as carried or dropped with the measured effect, like the lattice extras (numbers, width, spelling, katakana) and the dropped tables (`compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `emoji.tsv`). N1: offline, no user input log. N4: hide no worse metric. N6: nothing marked carried without measuring, nothing dropped without listing. SYNTHESIS § Evaluation report changes (`--default-check`, pattern of M007's `--composer-check`; accepts the sweet-zenz `x86_64-xsmall.txt`, no `runtime:` line, different `model:`; requires equal subset, seed and split; runs no model, so it reproduces after the deletion), § Measured effect of lattice extras and dropped tables, § Hold conditions under E4 — whose homophone/`strong_nats` drop is superseded by the owner ruling of 2026-12-16 "同音の保留を Mitsume で継ぐ (推奨) — …E4 の「継ぐか落とすかを測って報告」の範囲内で、意図（INTENT）は変えません。…" (PLAN.md Dependency notes): both are carried and their effect is measured on Mitsume. Owner cost rulings (verbatim): "推論を使い回す形に直して", "測り直しは最小限で" — this is the milestone's only latency session.

## Approach

- Quiet-host gate (LESSONS 005): write and test `--default-check` and the docs skeleton first; then stop with NEEDS-ORCHESTRATOR asking the owner to confirm the host is quiet (Windows VM and other heavy work stopped) and can stay quiet for about 1–1.5 hours — readings: (a) confirmed quiet, proceed; (b) not now, wait. Never measure on an unconfirmed host; a busy-host trial is never committed. Build `.#eval` from this task's tree before the session.
- Session (`unshare -rn`, nothing else heavy, back to back, same arguments apart from the converter): previous default `fluentim-eval --engine zenz --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` → `eval/baseline/m008-previous.txt`; then Mitsume final `fluentim-eval --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` (its default `threshold_nats` and `strong_nats` are the sweep's choice, recorded in `args:`; add `--quality-threads 8` only when `docs/m008-mitsume.md` records `differs`) → `eval/baseline/m008-mitsume.txt`. Stdout saved unedited. Record in the Log the owner's answer verbatim, the start/end time of each run and the per-pass p95. No other full run in this milestone; do not re-run any earlier report.
- `--default-check <previous default report> --baseline <recorded baseline> --report <Mitsume report>` (`crates/eval/src/default_check.rs`; only these three options, else usage error exit 2; reads files only, loads no model). Integer-hundredths arithmetic on printed values. Output in this order: `== default check ==`; `wrong-commit rate: mitsume <x>% vs previous <y>%: not higher: yes|no`; `wrong-commit rate: mitsume <x>% vs baseline <z>%: not higher: yes|no`; the same pair for `ajimee exact match` (`not lower`) and `judgment p95` (ms, `not higher`); `context-bearing exact match: mitsume <a>/<b> (<p>%) vs previous <c>/<d> (<q>%): not lower: yes|no`; reported lines (no verdict) for hold rate, keystrokes until flush mean, Mozc regression accuracy and peak resident memory with the value of each of the three reports (`n/a` where a report lacks it, e.g. the baseline's context line); `verdict: pass|fail` — `pass` exactly when every `yes|no` line is `yes`; exit 0 on `pass`, 1 on `fail`. Exit 1 with one `fluentim-eval: error:` line on stderr and nothing on stdout when a file is missing or not a report, lacks a needed line or `== latency ==`, or the three differ in `seed:`, `subset:` or typing split (absent `--typing-split` = test). It must accept `x86_64-xsmall.txt` (no `runtime:`, `model: zenz-v3.1-xsmall`). Wrong-commit, AJIMEE and context lines from the compared sections; p95 and RSS from `== latency ==` (LESSONS 004).
- `crates/eval/tests/default_check.rs`: order and format; zero-tolerance boundaries (equal → yes; one hundredth worse → no) for each metric against each file; context line from `== slices ==`; baseline without `runtime:` accepted; mismatched seed/subset/split → exit 1; missing option → exit 2; `fail` exit 1.
- After the session: `"$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > eval/baseline/m008-default-check.txt` (unedited). If the verdict is `fail`, commit nothing as passing and stop with NEEDS-ORCHESTRATOR quoting the output (never relax a limit; a p95 `no` on a quiet host may need one owner-approved remeasurement).
- Carried/dropped list in `docs/m008-mitsume.md` (Japanese prose around it), one line per item, format exactly `- <name>: carried — <effect>` or `- <name>: dropped — <effect>`, names exactly: `homophones`, `disagreement`, `unknown_word`, `reselected`, `strong_nats`, `numbers`, `english-spellings`, `long-vowels`, `release-phrases`, `greeting-phrases`, `casual-phrases`, `katakana`, `katakana-names`, `width`, `special.rs`, `compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `emoji.tsv`, `eval/everyday.tsv`, `eval/newwords.tsv`. Effects: dropped hold conditions (`disagreement`, and `unknown_word` if T007 dropped it) = the previous default's `<condition> off` ablation line minus its main typing line (wrong-commit, hold rate, keystrokes deltas); carried conditions (`homophones` and `reselected`, and `unknown_word` if T007 carried it) = Mitsume main minus its `<condition> off` line; `strong_nats` = carried with the `homophones` effect (it feeds only that condition) and the swept value from the `chosen:` line of `eval/baseline/m008-mitsume-dev-sweep.txt`; extras and tables = the `slice` lines of both reports (carried when Mitsume is not lower on the slice, else dropped with the delta; `not exercised (0 items)` printed as such); `special.rs` (emoji/date/calculator, not on fluentim's path) and `width` if not exercised, `eval/everyday.tsv`, `eval/newwords.tsv` (no reader) with effect 0 and the static reason. Every number cites its report and line. Also a result section: each SC1 comparison against both files, the E3 line, and the reported metrics, unfavourable ones as plainly as favourable (N4).
- `docs/evaluation.md`: `--default-check` (options, lines, rules E2/E3, exit codes), the three new files and how they were produced.
- No default, threshold or converter change in this task; no committed earlier report is edited.
- Task-local shape (no other task consumes it): `docs/m008-mitsume.md` carried/dropped lines in the exact format and names of Approach (the project Verify greps them).

## Interface contract

- `fluentim-eval --default-check <previous> --baseline <recorded baseline> --report <mitsume>`: file-only; output and exit codes as in Approach; `eval/baseline/m008-default-check.txt` is its unedited output over `eval/baseline/m008-previous.txt`, `eval/baseline/x86_64-xsmall.txt`, `eval/baseline/m008-mitsume.txt`.
- `fluentim-eval` argument `--quality-threads <n>` (`n >= 1`, Mitsume only; with `--engine zenz` a usage error, exit 2): Mitsume's thread count for the quality pass; absent ⇒ 1; in `args:` only when `n != 1`; `--compare` treats a recorded `args:` without it as 1.
- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `== slices ==` lines: `context-bearing exact match: <a>/<b> (<p>%)`, then `slice <name>: ajimee <a>/<b>, mozc <c>/<d>` or `slice <name>: not exercised (0 items)` for the fifteen names in Approach, in that order.
- `== ablation ==` lines: `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`.
- `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `sweet_fcitx5::MITSUME_STRONG_NATS` = the values of the sweep's `chosen: threshold-nats <x> strong-nats <y>` line.
- With `--adapter ime`: `--strong-nats <y>` is accepted (it stays a usage error, exit 2, for the M006 adapter); the defaults are `--threshold-nats` = `sweet_fcitx5::MITSUME_THRESHOLD_NATS` and `--strong-nats` = `sweet_fcitx5::MITSUME_STRONG_NATS`; `args:` always carries `--threshold-nats <x> --strong-nats <y>`.

## Intent coverage

- SC1
- SC2

## Acceptance criteria

1. (SC1, E1, E2, N1, N4) `eval/baseline/m008-previous.txt` and `eval/baseline/m008-mitsume.txt` were measured back to back in one owner-confirmed quiet session recorded in the Log, offline, with the same `machine:`, `seed:`, `subset:` lines, `--slices --ablation`, and `== latency ==` of 3 passes at 8 threads; the Mitsume report's `args:` carries `--adapter ime` and the sweep's `--threshold-nats` and `--strong-nats`; `eval/baseline/m008-default-check.txt` is the unedited `--default-check` output, reproduces byte for byte and ends `verdict: pass` (wrong-commit not higher, AJIMEE not lower, p95 not higher against both the previous default and `x86_64-xsmall.txt`; hold rate, keystrokes, Mozc and RSS reported).
2. (SC2, E3, E4, N6) the default-check's `context-bearing exact match` line says `not lower: yes`; `docs/m008-mitsume.md` has one `carried|dropped — <effect>` line for each of the 23 named items (`homophones` and `strong_nats` carried, owner ruling 2026-12-16), each effect taken from the committed reports' ablation or slice lines or the stated static reason.
3. `crates/eval/tests/default_check.rs` passes; `--default-check` reads files only and accepts only its three options; `docs/evaluation.md` documents it and the three files.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test default_check && p=eval/baseline/m008-previous.txt && m=eval/baseline/m008-mitsume.txt && for k in machine seed subset; do test "$(grep -m1 "^$k: " "$p")" = "$(grep -m1 "^$k: " "$m")" || exit 1; done && for f in "$p" "$m"; do grep -qx 'passes: 3' "$f" && grep -qx 'threads: 8' "$f" && grep -qx '== slices ==' "$f" && grep -qx '== ablation ==' "$f" && grep -qx '== latency ==' "$f" || exit 1; done && grep -Eq '^args: .*--engine zenz' "$p" && grep -Eq '^args: .*--adapter ime' "$m" && v=$(sed -n 's/^chosen: threshold-nats \([0-9.]*\) .*/\1/p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$v" && grep -Eq -- "^args: .*--threshold-nats $v( |\$)" "$m" && w=$(sed -n 's/^chosen: threshold-nats [0-9.]* strong-nats \([0-9.]*\) .*/\1/p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$w" && grep -Eq -- "^args: .*--strong-nats $w( |\$)" "$m" && grep -qF -- '- homophones: carried — ' docs/m008-mitsume.md && grep -qF -- '- strong_nats: carried — ' docs/m008-mitsume.md && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check "$p" --baseline eval/baseline/x86_64-xsmall.txt --report "$m" > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && grep -qx 'verdict: pass' "$t/d.txt" && grep -Eq '^context-bearing exact match: .*not lower: yes$' "$t/d.txt" && { "$ev/bin/fluentim-eval" --default-check "$p" --report "$m" >/dev/null 2>&1; test $? -eq 2; } && for n in homophones disagreement unknown_word reselected strong_nats numbers english-spellings long-vowels release-phrases greeting-phrases casual-phrases katakana katakana-names width special.rs compounds.tsv cost_adjustments.tsv vrchat.tsv tech_terms.tsv net_slang.tsv emoji.tsv eval/everyday.tsv eval/newwords.tsv; do grep -qF -- "- $n: carried — " docs/m008-mitsume.md || grep -qF -- "- $n: dropped — " docs/m008-mitsume.md || exit 1; done && grep -qF -- '--default-check' docs/evaluation.md && grep -qF 'm008-default-check.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after the homophone ruling): `homophones` and `strong_nats` move from dropped to carried (effect = Mitsume main minus `homophones off`; `strong_nats` also cites the swept value); the Mitsume report records both swept thresholds; Verify checks `--strong-nats` and the two carried lines.
