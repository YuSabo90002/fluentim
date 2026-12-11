---
id: T004
title: 評価コマンドを Nix の qemu-aarch64 で動かす出力を足し、縮めた固定の部分集合を計って決める
wave: 2
deps: [T001, T002]
status: done
agent: build_T004
base: 7dba7ae45b8a480bee3e8c6fca3898474a722094
worktree: null
task_branch: null
files:
  - nix/eval.nix
  - flake.nix
  - crates/eval/src/subset.rs
  - crates/eval/tests/subset.rs
---

# T004 — 評価コマンドを Nix の qemu-aarch64 で動かす出力を足し、縮めた固定の部分集合を計って決める

## Context

User ruling "Nix の qemu で確かめる（推奨）" (program SYNTHESIS § aarch64 test environment, § Cross-ISA identity requirement scope): the aarch64 quality baseline is measured under qemu-aarch64 user emulation from Nix, with no extra hardware; aarch64 latency is out of scope. Today's sweet-zenz takes the generic scalar matmul on aarch64 (`crates/zenz/src/kernels.rs:154-165`), so aarch64 scores may differ from x86_64; the baseline is per ISA and only repeat-identical on one machine. E6: the aarch64 baseline may use a reduced corpus subset if the full replay is too slow; the subset is fixed (named, seeded) and the same subset is also reported on x86_64. T001 created `subset.rs` with initial `Reduced` sizes (60 UD GSD test sentences, 50 AJIMEE items, 100 Mozc rows) and `nix/eval.nix`; T002 landed the typing replay. Read INTENT.md (SC3, E6, N3) fully.

## Approach

- Add `packages.x86_64-linux.eval-aarch64` and `apps.x86_64-linux.eval-aarch64` per the contract: build fluentim-eval for aarch64-linux (e.g. `pkgs.pkgsCross.aarch64-multiplatform`'s Rust platform over the same workspace and `Cargo.lock`) and wrap it so `bin/fluentim-eval-aarch64` runs it under Nix's `qemu-aarch64` (e.g. from `pkgs.qemu`) with `FLUENTIM_EVAL_EMULATION=qemu-aarch64`, the same `eval-data`, the same `.#fluentim` assets and the same sample; no host binfmt setup required. Before reusing the x86_64-built `system.dict` and the fetched zenz files, confirm from the dictionary reader that the file format is byte-order fixed (record the evidence in the Log); if it is not, build the dictionary for aarch64 instead.
- Do not change `.#fluentim`, `.#default`, the overlay, the devShell or `nix/package.nix`; keep `.#eval` working as T001 left it.
- Time the emulated replay on `--subset reduced --latency-passes 0` with T003-independent sections (data, typing) and, if needed, change only the `Reduced` size constants in `subset.rs` so the whole emulated reduced run (typing plus the AJIMEE and Mozc picks T003 adds) is expected to finish in about an hour on this machine; keep the pick seeded and named `reduced`. Record the measured wall times and the chosen sizes in the Log.
- `crates/eval/tests/subset.rs`: `pick` is deterministic for a seed, ascending, within bounds, of the documented `Reduced` size per corpus, and `Full`/`Smoke` behave as the contract says.
- Engine untouched (N3); no file outside this task's `files`.

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `latency`; `latency` is last and absent when `--latency-passes 0`. Peak resident memory is printed inside `== latency ==` (the measured section, INTENT C1), never in a section before it. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `fluentim_eval::subset::Subset { Full, Reduced, Smoke }`, `fluentim_eval::subset::Corpus { UdGsdTest, Ajimee, Mozc }` and `fluentim_eval::subset::pick(subset: Subset, seed: u64, corpus: Corpus, len: usize) -> Vec<usize>`: ascending indices into a corpus of `len` items; `Full` = all, `Smoke` = the first few in corpus order, `Reduced` = a seeded pick whose size per corpus is a `pub const` in `crates/eval/src/subset.rs`.
- `fluentim_eval::corpus::ajimee::load(data: &Path) -> anyhow::Result<Vec<AjimeeItem>>`, `AjimeeItem { pub index: String, pub context: String, pub reading: String, pub expected: Vec<String> }` (`reading` already normalised to hiragana).
- `fluentim_eval::corpus::mozc::load(data: &Path) -> anyhow::Result<Vec<MozcRow>>`, `MozcRow { pub file: String, pub label: String, pub key: String, pub value: String, pub command: String }` (`file` is `oss` or `regression`; `oss` rows first, each file in line order).
- `packages.<system>.eval-data` (`nix/eval-data.nix`): fixed-output fetches (commit + sha256) laid out in the store path as ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/oss.tsv, mozc/regression.tsv and ita/ (the ITA ruby transcript files), each source's licence file beside its data.
- `packages.<system>.eval` (`nix/eval.nix`) with `bin/fluentim-eval`, and `apps.<system>.eval`, so `nix run .#eval -- <args>` runs it.
- `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64`: an aarch64 build of fluentim-eval run under Nix's qemu-aarch64 user emulation, taking the same options with the same data and assets; and `apps.x86_64-linux.eval-aarch64`.
- The header's `emulation:` value comes from the run-time environment variable `FLUENTIM_EVAL_EMULATION` (unset → `none`); `commit:` comes from the flake revision baked in at build time (`self.rev`, else `self.dirtyRev`, else `unknown`).

## Intent coverage

- None

## Acceptance criteria

1. (E6) `unshare -rn "$(nix build .#eval-aarch64 --no-link --print-out-paths)/bin/fluentim-eval-aarch64" --subset reduced --latency-passes 0` completes and prints `isa: aarch64`, `emulation: qemu-aarch64`, `feature path: generic`, `subset: reduced` and a `== typing ==` section.
2. (E6) The same `--subset reduced` run of `.#eval` on x86_64 prints a `== data ==` section byte-identical to the emulated run's, so both ISAs report the same fixed subset.
3. `crates/eval/tests/subset.rs` pins `pick` and the `Reduced` sizes; the Log records the emulated wall time and the sizes chosen.
4. (N3) `.#fluentim` and `nix/package.nix` are unchanged.

## Verify

```bash
set -o pipefail; test -f crates/eval/tests/subset.rs && grep -q 'eval-aarch64' flake.nix && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test subset && a=$(nix build .#eval-aarch64 --no-link --print-out-paths) && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$a/bin/fluentim-eval-aarch64" --subset reduced --latency-passes 0 > "$t/arm.txt" && cat "$t/arm.txt" && grep -qx 'isa: aarch64' "$t/arm.txt" && grep -qx 'emulation: qemu-aarch64' "$t/arm.txt" && grep -qx 'feature path: generic' "$t/arm.txt" && grep -qx 'subset: reduced' "$t/arm.txt" && grep -qx '== typing ==' "$t/arm.txt" && unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > "$t/x86.txt" && grep -qx 'isa: x86_64' "$t/x86.txt" && diff <(sed -n '/^== data ==$/,/^== typing ==$/p' "$t/arm.txt") <(sed -n '/^== data ==$/,/^== typing ==$/p' "$t/x86.txt")
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
- 2026-12-12 — build_T004 (coder): implemented.
  - flake.nix: `packages.x86_64-linux.eval-aarch64` and `apps.x86_64-linux.eval-aarch64` (x86_64-linux only, via `lib.optionalAttrs`); `.#fluentim`, `.#default`, overlay, devShell and `nix/package.nix` untouched; `.#eval` keeps the same derivation inputs.
  - nix/eval.nix: the buildRustPackage is now a function of `rustPlatform`; with `aarch64Cross = pkgs.pkgsCross.aarch64-multiplatform` and `qemuUser = pkgs.qemu-user` (10.2.4) it cross-builds fluentim-eval for aarch64-unknown-linux-gnu over the same src and Cargo.lock, with the same baked `eval-data`, x86_64 `.#fluentim` `share/fluentim` assets, reading sample and rev, and wraps it as `bin/fluentim-eval-aarch64` = `FLUENTIM_EVAL_EMULATION=qemu-aarch64 exec qemu-aarch64 <aarch64 fluentim-eval> "$@"`. No host binfmt used (`/proc/sys/fs/binfmt_misc` not consulted; qemu-aarch64 is invoked explicitly and loads the aarch64 glibc interpreter from its absolute store path).
  - Byte-order evidence for reusing the x86_64-built assets: `crates/engine/src/dict.rs` header doc "all integers little-endian"; reader uses `u64/u32/u16::from_le_bytes` (rd_u64/rd_u32/rd_u16, `connection()` i16::from_le_bytes) and the writer `to_le_bytes`; the only raw slice cast (`connection_row_le`) is `#[cfg(target_endian = "little")]`; `word_keys.rs` uses from_le_bytes. zenz safetensors are decoded with `f32/u16::from_le_bytes` (`crates/zenz/src/model/weights.rs`, `gguf.rs`). aarch64-linux is little-endian anyway. So system.dict and the zenz files are reused, not rebuilt.
  - Timing (this machine: AMD Ryzen 7 9800X3D, 16 CPUs). Native x86_64 `--subset reduced --latency-passes 0` with 60 UD lines, uncontended: engine load 0.6 s, typing 29.6 s, AJIMEE 50 items 1.6 s, Mozc 100 rows 0.45 s, total 32.8 s. Emulated (qemu-aarch64, default --threads 8): engine load 42 s; smoke ITA lines 1–3 took 20.4 s / 74.5 s / 497.9 s vs native 0.05 / 0.18 / 1.21 s, i.e. about 410x; with 60 UD lines the emulated run was on line 6/60 after ~22 min (line 2 81 s, line 5 >9 min), projecting ~3.5 h typing + ~11 min AJIMEE + ~3 min Mozc — far over an hour; that run was stopped.
  - Chosen sizes: `REDUCED_UD_GSD_TEST` 60 → 15; `REDUCED_AJIMEE` 50 and `REDUCED_MOZC` 100 unchanged. Native with 15 lines: typing 7.54 s, AJIMEE 1.67 s, Mozc 0.46 s (≈ 9.7 s → ≈ 66 min emulated projected). Measured: the emulated reduced run inside the Verify took about 68 min wall (qemu process still running at 01:07:55 elapsed, finished within the next 3 min); the whole Verify (cargo test, cross build, emulated and native runs) took 4151 s. Pick stays seeded (`seeded_sample(seed ^ salt)`) and named `reduced`; the 15-line pick is the first 15 draws of the former 60-line shuffle.
  - crates/eval/tests/subset.rs: pins the Reduced sizes (15/50/100), determinism, strict ascending order and bounds per corpus, seed and corpus-salt dependence, short-corpus = all, a pinned splitmix64 sample (`seeded_sample(20261211, 100, 5) == [25, 29, 43, 45, 54]`), `Full` = all, `Smoke` = first few independent of seed.
  - Follow-up for the docs owner (T005 also lists docs/evaluation.md; not in this task's files): docs/evaluation.md line 55 still says `reduced` is 60 UD GSD sentences; it is now 15.
  - Verify (`dispatch_driver.py verify --task-id T004`): status pass, exit 0 (not evidence). Emulated header: `isa: aarch64`, `feature path: generic`, `emulation: qemu-aarch64`, `subset: reduced`, `machine: ARMv8 Processor rev 0 (v8l)`; `== data ==` identical to the x86_64 run.
- 2026-12-11 — orchestrator Verify (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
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
- 2026-12-11 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t004-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 10/10
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t004-verify' is dirty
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
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
