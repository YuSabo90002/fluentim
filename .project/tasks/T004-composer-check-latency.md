---
id: T004
title: 静かな機械で古い合成器の版と自前の合成器の版を同じ引数で続けて全体を測り、前の既定の報告との違い・誤確定率・AJIMEE・判定の遅延 p95 の判定（--composer-check、ファイルを読むだけ）を記録して文書にする
wave: 2
deps: [T003]
status: done
agent: build_T004
base: 1c9538e99c108c5045e09f703c6f731f145e907f
worktree: null
task_branch: null
files:
  - crates/eval/src/composer_check.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/main.rs
  - crates/eval/tests/composer_check.rs
  - eval/baseline/own-x86_64-xsmall-m007-old.txt
  - eval/baseline/own-x86_64-xsmall-m007.txt
  - eval/baseline/own-x86_64-xsmall-m007-check.txt
  - docs/evaluation.md
---

# T004 — 静かな機械で古い合成器の版と自前の合成器の版を同じ引数で続けて全体を測り、前の既定の報告との違い・誤確定率・AJIMEE・判定の遅延 p95 の判定（--composer-check、ファイルを読むだけ）を記録して文書にする

## Context

SC2: the evaluation command's report on the same machine is identical to the previous default's in the non-latency sections, or differs only by the reported effect of the dropped tables with wrong-commit rate at most 0.10 percentage points higher and AJIMEE accuracy not lower, and judgment latency p95, measured back to back with the previous composer on the same quiet host, at most 5 % higher. E6 (owner ruling "誤確定率だけ 0.1 ポイントまで許す"): wrong-commit at most +0.10 pt, AJIMEE not lower with zero tolerance, both at their printed two decimals. E7 ("続けて測り、5% まで許す"): p95 of the old and own composer builds measured back to back on the owner's quiet host after explicit owner confirmation (LESSONS 005), same arguments and thread count; own at most 5 % above old. N4: hide no worse metric — every non-latency difference and the p95 comparison are printed. The previous default is the committed M005 report `eval/baseline/own-x86_64-xsmall.txt` (zenz-v3.1-xsmall, own runtime int8, full, test split, seed 20261211, 2.7 / 1.39, hold 3, 8 threads, 3 latency passes, `machine: AMD Ryzen 7 9800X3D 8-Core Processor`). Owner cost rulings (verbatim, M006): "推論を使い回す形に直して", "測り直しは最小限で".

## Approach

- Quiet-host gate (LESSONS 005): before any latency run, stop with NEEDS-ORCHESTRATOR asking the owner to confirm the host is quiet (Windows VM and other heavy work stopped) and that they can leave it quiet for about 1–1.5 hours — readings: (a) confirmed quiet, proceed; (b) not now, wait. Never measure on an unconfirmed host; a busy-host trial is never committed. Write the code, tests and docs first so the session only runs the two measurements.
- Builds: the old composer build is `.#eval` built from a clean checkout of T003's frontmatter `base` SHA (the tree before the switch landed, still on sweet-engine's composer), so its header reads `commit: <that sha>`; the own composer build is `.#eval` from this task's tree. Build both before the session.
- Session: with networking disabled (`unshare -rn`) and nothing else heavy running, run the old build then the own build back to back, each `fluentim-eval` with no options (the defaults are the previous default's args: `--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39`). Save stdout unedited as `eval/baseline/own-x86_64-xsmall-m007-old.txt` and `eval/baseline/own-x86_64-xsmall-m007.txt`. Expected about 30–45 minutes each. Record in the Log the owner's answer verbatim, start/end times of both runs, and the per-pass p95. These are the only full runs of the milestone: do not rerun `eval/baseline/own-x86_64-xsmall.txt` (its quality sections are the previous default, compared file to file) and do not make a separate `--compare` full run.
- New mode `fluentim-eval --composer-check <previous report> --latency-old <old composer report> --report <own composer report>` (`crates/eval/src/composer_check.rs`, like `--versus`: reads three files, runs nothing, loads no model; only these three options, else usage error exit 2). Reuse `compare::comparable` / `compare::diff` for the non-latency comparison. Arithmetic on the printed values in integer hundredths (no floating-point rounding at the limits). Output, exactly in this order: `== composer check ==`; `non-latency sections: identical` or `non-latency sections: <n> differing lines` followed by every line of `compare::diff(previous, own)` verbatim; `old composer non-latency sections: identical` or `old composer non-latency sections: <n> differing lines` (previous vs old); `wrong-commit rate: own <x>% vs previous <y>%: <+|-><d> pt (limit +0.10): ok|over`; `ajimee exact match: own <x>% vs previous <y>%: not lower: yes|no`; `judgment p95: own <a> ms vs old <b> ms: <+|-><p>% (limit +5.00%): ok|over` (`<d>` and `<p>` with two decimals, `<p>` = (own / old − 1) × 100 rounded toward +∞ so a value just over the limit never prints `+5.00%`); `verdict: pass|fail`. `pass` exactly when the old composer line is `identical`, wrong-commit is `ok`, AJIMEE is `yes` and p95 is `ok`; exit 0 on `pass`, 1 on `fail` or when a file is missing, not a fluentim-eval report, lacks a needed line or `== latency ==` (old and own), or the three reports' `machine:`, `seed:`, `subset:` or `args:` lines differ (one `fluentim-eval: error:` line on stderr, nothing on stdout); usage errors exit 2. The own report's wrong-commit and AJIMEE come from its `== typing ==` / `== conversion ==` lines, p95 from the `judgment p95:` line inside `== latency ==` of the own and old reports.
- `crates/eval/tests/composer_check.rs`: line order and format; identical sections → `non-latency sections: identical`; a differing line printed verbatim and counted; wrong-commit `6.93%` vs `6.83%` → `+0.10 pt … ok`, `6.94%` → `over`; AJIMEE equal → `yes`, one item lower → `no`; p95 `63.48 ms` vs `60.46 ms` → `+5.00% … ok`, `63.49 ms` → `over`; old report differing from the previous → `fail`; mismatched `args:`/`seed:`/`subset:`/`machine:` or a missing latency section → exit 1 with one error line; missing option → exit 2; built command exit 0 on `pass`, 1 on `fail`.
- After the session: `"$ev/bin/fluentim-eval" --composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt > eval/baseline/own-x86_64-xsmall-m007-check.txt` (unedited). If the verdict is `fail`, commit nothing as passing: stop with NEEDS-ORCHESTRATOR with the check output (a p95 `over` on a quiet host may need one owner-approved remeasurement; never relax a limit).
- `docs/evaluation.md`: document `--composer-check` (options, lines, rules E6/E7, exit codes), the three M007 files and how they were produced (builds, commits, quiet-host session, back to back), and a section on the M007 result: the non-latency outcome, wrong-commit, AJIMEE, p95 old vs own with sources, and the dropped tables' effect — the corpus and table-spelling differences counted in `eval/baseline/composer-equality.txt` per table and whether they changed any evaluation line. Keep the baseline grouping from T002 accurate (the new files are own-runtime reports; the check output is a header-less summary).
- No IME default, converter, scorer, threshold or `hold` changes; no committed earlier baseline is edited.

## Interface contract

- Switch effect consumed by T004: after T003, `InputMachine`, `fluentim_input::{classify, english_word}` and `fluentim_eval::keys::{compose, round_trip}` run on `fluentim_input::kana::Composer` and `fluentim_input::words`; `fluentim-eval` has no `--equality` option; the old composer build is `.#eval` built at T003's frontmatter `base` SHA.

## Intent coverage

- SC2

## Acceptance criteria

1. (SC2, E6, E7, N4) `eval/baseline/own-x86_64-xsmall-m007-old.txt` (old composer build, `commit:` = T003's `base`) and `eval/baseline/own-x86_64-xsmall-m007.txt` (own composer build) were measured back to back in one owner-confirmed quiet session recorded in the Log, with the same `machine:`, `seed:`, `subset:` and `args:` lines as `eval/baseline/own-x86_64-xsmall.txt` and a `== latency ==` section of 3 passes at 8 threads; `eval/baseline/own-x86_64-xsmall-m007-check.txt` is the unedited `--composer-check` output over the three files, reproduces byte for byte, and ends `verdict: pass` — non-latency sections identical to the previous default or every differing line printed with wrong-commit at most +0.10 pt and AJIMEE not lower, the old build's non-latency sections identical to the previous default, and own p95 at most 5.00 % above the old build's.
2. `crates/eval/tests/composer_check.rs` passes (format, limits at their exact boundaries, failure and error exits); `--composer-check` reads files only and accepts only its three options.
3. `docs/evaluation.md` documents `--composer-check`, the three files with their sources and the session, and the M007 result including the dropped tables' effect from `eval/baseline/composer-equality.txt`; `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` stays `compare: identical`; no IME default changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/composer_check.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test composer_check && p=eval/baseline/own-x86_64-xsmall.txt && o=eval/baseline/own-x86_64-xsmall-m007-old.txt && n=eval/baseline/own-x86_64-xsmall-m007.txt && for k in machine seed subset args; do test "$(grep -m1 "^$k: " "$o")" = "$(grep -m1 "^$k: " "$p")" && test "$(grep -m1 "^$k: " "$n")" = "$(grep -m1 "^$k: " "$p")" || exit 1; done && b=$(sed -n 's/^base: *//p' .project/tasks/T003-switch-remove-sweet-imports.md) && test -n "$b" && test "$b" != null && grep -qx "commit: $b" "$o" && grep -qx 'passes: 3' "$o" && grep -qx 'passes: 3' "$n" && grep -qx 'threads: 8' "$o" && grep -qx 'threads: 8' "$n" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --composer-check "$p" --latency-old "$o" --report "$n" > "$t/c.txt" && cmp "$t/c.txt" eval/baseline/own-x86_64-xsmall-m007-check.txt && grep -qx 'verdict: pass' "$t/c.txt" && { "$ev/bin/fluentim-eval" --composer-check "$p" --report "$n" >/dev/null 2>&1; test $? -eq 2; } && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && grep -qF -- '--composer-check' docs/evaluation.md && grep -qF 'own-x86_64-xsmall-m007-check.txt' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — build_T004 (coder): pre-session work done. Added `fluentim-eval --composer-check <previous> --latency-old <old> --report <own>` (crates/eval/src/composer_check.rs; cli.rs `ComposerCheck` + parse branch allowing only the three options, else exit 2; main.rs exit 0 pass / 1 fail or error; lib.rs module). Reuses `compare::comparable`/`compare::diff`; integer-hundredths arithmetic; p95 percent rounded toward +inf; `<n> differing lines` = number of `compare::diff` lines (each `-`/`+` line counted). crates/eval/tests/composer_check.rs: 9 tests pass (`cargo test --locked -p fluentim-eval --test composer_check` in devShell with FLUENTIM_TEST_ASSETS); against/versus/hold_sweep tests still pass. docs/evaluation.md: options, `--composer-check` section, baseline grouping (check output is header-less), M007 section with files, builds, session commands and dropped-table effect from composer-equality.txt; the `### 結果` paragraph is a placeholder to fill after the session. Old composer build prebuilt: /nix/store/dsq5ynpgwk18w2c170qwshkrc6gnb6kd-fluentim-eval-0.1.0 (from `git+file://…?rev=cb6151a0a475bd313193852c8c60a614e4643e75#eval`, embeds that commit). Own build note: `nix build .#eval` in the worktree fails (E0583) because the git flake source omits the untracked new file crates/eval/src/composer_check.rs; it builds from a copy of HEAD plus the changed files (/nix/store/9vrbmyi17kzamyhplpdq9vv0sbkfxsky-fluentim-eval-0.1.0, usage exit 2 confirmed). For the session the own `.#eval` needs the new files in the index (orchestrator-owned Git step, e.g. `git add -N crates/eval/src/composer_check.rs crates/eval/tests/composer_check.rs`); the coder made no Git change. No latency or full measurement has been run. Verify not run yet (needs the three baseline files).
- 2026-12-16 — NEEDS-ORCHESTRATOR: Has the owner confirmed the host is quiet now (Windows VM and other heavy work stopped) and that it can stay quiet for about 1–1.5 hours for the back-to-back old/own full runs (LESSONS 005)? — readings: (a) confirmed quiet, proceed with the session; (b) not now, wait.
- 2026-12-16 — Orchestrator answer: (a) confirmed quiet, proceed — owner ruling verbatim "静かにした、測ってよい (推奨) — 今から 1〜1.5 時間、重い作業をしない。これが最後の重い実行で、終われば波 2 のレビューと出荷に進める" (asked 10:05 JST). Orchestrator ran `git add -N crates/eval/src/composer_check.rs crates/eval/tests/composer_check.rs` so the worktree flake sees the new files. — T004 Approach (Quiet-host gate), LESSONS 005
- 2026-12-16 — build_T004 (coder): session run after the orchestrator answer (owner ruling verbatim: "静かにした、測ってよい (推奨) — 今から 1〜1.5 時間、重い作業をしない。これが最後の重い実行で、終われば波 2 のレビューと出荷に進める", 10:05 JST). Own build /nix/store/c3p90brf1qgjk8lfjyqmj8401c234znb-fluentim-eval-0.1.0 (commit 1c9538e…-dirty); old build /nix/store/dsq5ynpgwk18w2c170qwshkrc6gnb6kd-fluentim-eval-0.1.0 (commit cb6151a0a475bd313193852c8c60a614e4643e75). `unshare -rn`, no options, back to back, nothing else run: old 2026-12-16T10:06:36+09:00 → 10:31:25 (exit 0), own 10:31:25 → 10:56:14 (exit 0). Per-pass p95: old 59.93 / 59.86 / 59.86 ms (p95 59.86, p50 12.79); own 59.59 / 60.02 / 60.41 ms (p95 59.95, p50 12.83). `--composer-check` exit 0: non-latency sections 4 differing lines (only `score-dump hash` and `cold-prefill hash` 9f1421d1cce4bf95 → 69fabefe03c6c067; score calls equal), old composer non-latency identical, wrong-commit +0.00 pt ok, AJIMEE 73.37 vs 73.37 yes, p95 +0.16% ok, `verdict: pass`. docs/evaluation.md result paragraph filled.
- 2026-12-16 — build_T004 (coder): Verify via `dispatch_driver.py verify --task-id T004`: status pass, exit 0 (composer_check 9/9, header/commit/passes/threads checks, check output cmp identical with `verdict: pass`, missing-option exit 2, `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`, docs greps). Not evidence; landing reruns it. Ready.
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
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
- 2026-12-16 — orchestrator regression Verify of T003 (supersedes T002) (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  ```
- 2026-12-16 — orchestrator regression Verify of T002 retired: superseded by T003
