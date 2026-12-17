---
id: T009
title: 静かな機械で前の既定と Mitsume の最終の構成を同じ引数で続けて測り、ファイルだけを読む --default-check の判定と、持ち込んだもの・捨てたものとその効果の一覧を記録する
wave: 4
deps: [T008, T006]
status: done
agent: build_T009
base: 28c81e84f82690d59396bdeb014b3c7fe56695c2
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
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test default_check && p=eval/baseline/m008-previous.txt && m=eval/baseline/m008-mitsume.txt && for k in machine seed subset; do test "$(grep -m1 "^$k: " "$p")" = "$(grep -m1 "^$k: " "$m")" || exit 1; done && for f in "$p" "$m"; do grep -qx 'passes: 3' "$f" && grep -qx 'threads: 8' "$f" && grep -qx '== slices ==' "$f" && grep -qx '== ablation ==' "$f" && grep -qx '== latency ==' "$f" || exit 1; done && grep -qx 'model: zenz-v3.1-xsmall' "$p" && grep -Eq '^args: .*--adapter ime' "$m" && v=$(sed -n 's/^chosen: threshold-nats \([0-9.]*\) .*/\1/p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$v" && grep -Eq -- "^args: .*--threshold-nats $v( |\$)" "$m" && w=$(sed -n 's/^chosen: threshold-nats [0-9.]* strong-nats \([0-9.]*\) .*/\1/p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$w" && grep -Eq -- "^args: .*--strong-nats $w( |\$)" "$m" && grep -qF -- '- homophones: carried — ' docs/m008-mitsume.md && grep -qF -- '- strong_nats: carried — ' docs/m008-mitsume.md && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check "$p" --baseline eval/baseline/x86_64-xsmall.txt --report "$m" > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && grep -qx 'verdict: pass' "$t/d.txt" && grep -Eq '^context-bearing exact match: .*not lower: yes$' "$t/d.txt" && { "$ev/bin/fluentim-eval" --default-check "$p" --report "$m" >/dev/null 2>&1; test $? -eq 2; } && for n in homophones disagreement unknown_word reselected strong_nats numbers english-spellings long-vowels release-phrases greeting-phrases casual-phrases katakana katakana-names width special.rs compounds.tsv cost_adjustments.tsv vrchat.tsv tech_terms.tsv net_slang.tsv emoji.tsv eval/everyday.tsv eval/newwords.tsv; do grep -qF -- "- $n: carried — " docs/m008-mitsume.md || grep -qF -- "- $n: dropped — " docs/m008-mitsume.md || exit 1; done && grep -qF -- '--default-check' docs/evaluation.md && grep -qF 'm008-default-check.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after the homophone ruling): `homophones` and `strong_nats` move from dropped to carried (effect = Mitsume main minus `homophones off`; `strong_nats` also cites the swept value); the Mitsume report records both swept thresholds; Verify checks `--strong-nats` and the two carried lines.
- 2026-12-16 — build_T009: `--default-check` written (`crates/eval/src/default_check.rs`; `cli.rs` options `--default-check`/`--baseline` with `--report`, only these three, else usage exit 2; `main.rs` dispatch, exit 0 pass / 1 fail or error; `lib.rs` module). Tests `crates/eval/tests/default_check.rs` (order/format, zero-tolerance boundaries per metric per file, context from `== slices ==`, committed `x86_64-xsmall.txt` accepted, seed/subset/split mismatch → error, missing lines/latency → error, option rules, built command exits 0/1/2): `cargo test --locked -p fluentim-eval --test default_check` 8 passed. Also composer_check, hold_sweep, against, versus, lib tests pass (sweep.rs `shared_equals_fresh…` needs `FLUENTIM_TEST_MITSUME_IME`, unrelated env). Docs skeleton: `docs/evaluation.md` `--default-check` section + three-file table; `docs/m008-mitsume.md` T009 section with placeholders (no carried/dropped lines yet — N6). No measurement run; m008-previous/mitsume/default-check files not created.
- 2026-12-16 — build_T009: NEEDS-ORCHESTRATOR: オーナーに確認してください — この機械は今静かですか（Windows VM やほかの重い作業を止めてあり）、このまま約 1〜1.5 時間静かに保てますか？ 前の既定と Mitsume を続けて測る、この milestone でただ一度の遅延の測定です（LESSONS 005） — readings: (a) 静かなことを確かめた、測ってよい; (b) 今はだめ、待つ
- 2026-12-16 — orchestrator: Orchestrator answer: (a) confirmed quiet, proceed — owner ruling verbatim "(a) 静か、測ってよい — 重い作業を止めてあり、1〜1.5 時間そのままにできる。" (2026-12-16, interactive question; task Approach Quiet-host gate, LESSONS 005)
- 2026-12-16 — build_T009: session not started. `nix build .#eval` from the worktree fails (E0583 `file not found for module default_check`): the git flake source omits the untracked new files `crates/eval/src/default_check.rs` and `crates/eval/tests/default_check.rs`. The coder makes no Git change; precedent M007 T004 / M008 T003–T008: the orchestrator ran `git add -N` on new files. No measurement run; host still owner-confirmed quiet (22:13 JST, load avg 4.68 from the build).
- 2026-12-16 — build_T009: NEEDS-ORCHESTRATOR: please run `git add -N crates/eval/src/default_check.rs crates/eval/tests/default_check.rs` (intent-to-add only) so `.#eval` builds from this task's tree, then redispatch — readings: (a) orchestrator runs the intent-to-add and the session proceeds under the existing quiet-host confirmation; (b) build `.#eval` from a `path:` copy of HEAD plus the changed files instead (report `commit:` line would differ from the worktree build)
- 2026-12-16 — orchestrator: Orchestrator answer: (a) — ran `git add -N crates/eval/src/default_check.rs crates/eval/tests/default_check.rs` (new declared files, intent-to-add so the Nix flake sees them; same as T003–T008); the owner quiet-host confirmation above stands.
- 2026-12-16 — build_T009: session run under the owner's quiet-host confirmation (verbatim "(a) 静か、測ってよい — 重い作業を止めてあり、1〜1.5 時間そのままにできる。"). `.#eval` built from this task's tree after the orchestrator's `git add -N` (/nix/store/5ziynb5fvv9lan0r2l3j0mi639bfly88-fluentim-eval-0.1.0); waited 90 s after the build (loadavg 3.34 at start). Offline via `unshare -rn`, back to back, nothing else run:
  - previous default `--engine zenz --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` → eval/baseline/m008-previous.txt: 22:17:26–22:47:31 JST (30m05s), exit 0; per-pass p95 60.05 / 59.92 / 59.74 ms, p95 59.95 ms, RSS 1513 MiB.
  - Mitsume `--engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` (no `--quality-threads`: docs record `equal`) → eval/baseline/m008-mitsume.txt: 22:47:31–22:54:34 JST (7m03s), exit 0; per-pass p95 13.97 / 13.96 / 14.01 ms, p95 13.98 ms, RSS 316 MiB; args carry `--threshold-nats 1.0 --strong-nats 3.0`.
  - `--default-check` → eval/baseline/m008-default-check.txt (unedited), exit 0, `verdict: pass`, context-bearing 77/89 (86.52%) vs 58/89 (65.17%) `not lower: yes`; reproduces byte for byte (cmp).
  - docs/m008-mitsume.md: T009 section filled (session table, verbatim check output, per-pass p95, unfavourable numbers per N4, 23 carried/dropped lines with cited report lines).
- 2026-12-16 — build_T009: Verify via dispatch_driver: fail (exit 1). cargo test default_check 8 passed; every later Verify step passes when run by hand EXCEPT `grep -Eq '^args: .*--engine zenz' "$p"`: the zenz run's canonical `args:` never carries `--engine` (cli.rs `canonical_args`: "A zenz run's `args:` has no `--engine`"); m008-previous.txt has `args: --model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39 --slices --ablation`. The report must stay unedited and remeasuring needs owner approval, so this is a Verify/contract defect.
- 2026-12-16 — build_T009: NEEDS-ORCHESTRATOR: the Verify check `grep -Eq '^args: .*--engine zenz' "$p"` cannot pass on the unedited previous-default report because zenz `args:` lines never record `--engine` — how should this be resolved? — readings: (a) planner corrects the task Verify to identify the previous default another way (e.g. `grep -qx 'model: zenz-v3.1-xsmall' "$p"` or `^args: --model xsmall `), keeping the committed measurement; (b) change `canonical_args` to emit `--engine zenz` and remeasure the previous default (needs owner approval for a second latency session; changes the `args:` of every future zenz report)
- 2026-12-16 — orchestrator: Orchestrator answer: (a) — documented plan defect repair of Verify only: `grep -Eq '^args: .*--engine zenz' "$p"` replaced by `grep -qx 'model: zenz-v3.1-xsmall' "$p"` (a zenz report's `args:` never records `--engine`, crates/eval/src/cli.rs `canonical_args`; AC1 does not require it; SYNTHESIS § Evaluation report changes identifies the previous default by its `model:` line; no remeasurement per owner cost ruling "測り直しは最小限で"). Owner ruling verbatim: "Verify だけ直す (推奨) — 再計測なし。その行を `grep -qx 'model: zenz-v3.1-xsmall'` に差し替える計画の不具合修正として記録。退避済みの成果をいったん作業ツリーから外し、T009 を pending に戻して修正をコミット、同じ成果を戻して正式な Verify と着地。「測り直しは最小限で」に合う。" The attempt's work (code, docs, the three unedited session reports) is preserved byte for byte in /home/yuta/.gsd-path/backup/M008-T009-20261216T225722 (sha256 m008-previous.txt 36194203…d174, m008-mitsume.txt 49fa757d…ec, m008-default-check.txt 1dacc76f…0823); the primary was restored to HEAD and the task returned to pending for redispatch from the repaired contract.
- 2026-12-16 — build_T009 (redispatch at base 28c81e8): restored from /home/yuta/.gsd-path/backup/M008-T009-20261216T225722 with `cp -p`, `cmp` identical for all ten files (cli.rs, default_check.rs, lib.rs, main.rs, tests/default_check.rs, docs/evaluation.md, docs/m008-mitsume.md, the three reports); backup task file not copied; no remeasurement. sha256: m008-previous.txt 36194203466c74409af1e2fa3afb7fafacdb75c3c9d1de9fb225c5d72dcab3ac, m008-mitsume.txt 49fa757dbe5bf7ad69b1f7ca664808d670262d52b89f93af266fbee89210d174, m008-default-check.txt 1dacc76ff9c8192ef65362350f79b7f33972750b52d813c5ee30a5451ca40823 (prefixes match the recorded ones; the recorded suffixes "…d174" for previous and "…ec" for mitsume look transposed/truncated — the files are byte-identical to the backup). Verify not run yet: the five new files are untracked (`??`).
- 2026-12-16 — build_T009: NEEDS-ORCHESTRATOR: intent-to-add — please run `git add -N crates/eval/src/default_check.rs crates/eval/tests/default_check.rs eval/baseline/m008-previous.txt eval/baseline/m008-mitsume.txt eval/baseline/m008-default-check.txt` so `.#eval` builds from this tree, then redispatch for the Verify — readings: (a) orchestrator runs the intent-to-add and I run the Verify; (b) other instruction
- 2026-12-16 — orchestrator: correction to the repair entry above: its abbreviated hashes were mistyped. Full sha256 of the preserved reports: m008-previous.txt 36194203466c74409af1e2fa3afb7fafacdb75c3c9d1de9fb225c5d72dcab3ac, m008-mitsume.txt 49fa757dbe5bf7ad69b1f7ca664808d670262d52b89f93af266fbee89210d174, m008-default-check.txt 1dacc76ff9c8192ef65362350f79b7f33972750b52d813c5ee30a5451ca40823. Orchestrator answer: ran `git add -N` for the five new declared files (intent-to-add).
- 2026-12-16 — build_T009: Verify via `dispatch_driver.py verify --task-id T009` after the orchestrator's intent-to-add: pass (exit 0; `cargo test --test default_check` 8 passed; report header/section checks, `model: zenz-v3.1-xsmall`, `--adapter ime` and swept `--threshold-nats 1.0`/`--strong-nats 3.0`, rebuilt `--default-check` output `cmp`-identical to m008-default-check.txt with `verdict: pass` and context `not lower: yes`, usage exit 2, all 23 carried/dropped lines, docs/evaluation.md mentions). No remeasurement. Ready for orchestrator landing.
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
     Compiling fluentim-rule v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/rule)
     Compiling fluentim-log v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/log)
     Compiling fluentim-input v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/input)
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling fluentim-mitsume v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/mitsume)
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/fcitx5)
     Compiling fluentim-eval v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/eval)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 27.59s
       Running tests/default_check.rs (target/debug/deps/default_check-7a91bcd2c9a3a07b)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify' is dirty
  ```
- 2026-12-16 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 81/100
  fluentim-eval: Mozc row 82/100
  fluentim-eval: Mozc row 83/100
  fluentim-eval: Mozc row 84/100
  fluentim-eval: Mozc row 85/100
  fluentim-eval: Mozc row 86/100
  fluentim-eval: Mozc row 87/100
  fluentim-eval: Mozc row 88/100
  fluentim-eval: Mozc row 89/100
  fluentim-eval: Mozc row 90/100
  fluentim-eval: Mozc row 91/100
  fluentim-eval: Mozc row 92/100
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  ```
- 2026-12-16 — orchestrator regression Verify of T005 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify/crates/fcitx5)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.96s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-d4cd581e64ce7daf)
       Running tests/config_txt.rs (target/debug/deps/config_txt-e6ffec3907138688)
       Running tests/keysym.rs (target/debug/deps/keysym-f61b9a359983e9b4)
       Running tests/log_gate.rs (target/debug/deps/log_gate-84b1ed32438344ba)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-2984b855d7008a86)
       Running tests/worker.rs (target/debug/deps/worker-cb16bfa0063a57cc)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:3096764): GLib-GIRepository-WARNING **: 23:02:50.627: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-16 — orchestrator regression Verify of T006 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  
  fluentim-eval: curves line 1/15
  fluentim-eval: curves line 2/15
  fluentim-eval: curves line 3/15
  fluentim-eval: curves line 4/15
  fluentim-eval: curves line 5/15
  fluentim-eval: curves line 6/15
  fluentim-eval: curves line 7/15
  fluentim-eval: curves line 8/15
  fluentim-eval: curves line 9/15
  fluentim-eval: curves line 10/15
  fluentim-eval: curves line 11/15
  fluentim-eval: curves line 12/15
  fluentim-eval: curves line 13/15
  fluentim-eval: curves line 14/15
  fluentim-eval: curves line 15/15
  fluentim-eval: ablation: 691 inference calls, 2069 reused
  ```
- 2026-12-16 — orchestrator regression Verify of T007 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
     --> crates/engine/src/english.rs:188:15
      |
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running tests/ime.rs (target/debug/deps/ime-6491d3c06aa46024)
  ```
- 2026-12-16 — orchestrator regression Verify of T008 (sidecar gsd-path-verify/task-t009-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: curves line 270/284
  fluentim-eval: curves line 271/284
  fluentim-eval: curves line 272/284
  fluentim-eval: curves line 273/284
  fluentim-eval: curves line 274/284
  fluentim-eval: curves line 275/284
  fluentim-eval: curves line 276/284
  fluentim-eval: curves line 277/284
  fluentim-eval: curves line 278/284
  fluentim-eval: curves line 279/284
  fluentim-eval: curves line 280/284
  fluentim-eval: curves line 281/284
  fluentim-eval: curves line 282/284
  fluentim-eval: curves line 283/284
  fluentim-eval: curves line 284/284
  fluentim-eval: sweep: 38023 inference calls, 2919949 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t009-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:3235048): GLib-GIRepository-WARNING **: 23:33:02.480: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
