---
id: T003
title: 評価コマンドで自前のランタイムを測る — --runtime と --kernel、黄金のスコアのハッシュ（温かい・冷たい）、長さの保留の数、x86_64 と qemu-aarch64 で同じハッシュ
wave: 1
deps: [T002]
status: done
agent: build_T003
base: fc3b39d0ae09991e73a9abcba47a19dff7c752f1
worktree: null
task_branch: null
files:
  - Cargo.lock
  - crates/eval/Cargo.toml
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/machine.rs
  - crates/eval/src/latency.rs
  - crates/eval/src/replay.rs
  - crates/eval/src/typing.rs
  - crates/eval/src/stats.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/golden.rs
  - crates/eval/tests/support/mod.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/golden_bits.rs
  - docs/evaluation.md
  - eval/baseline/own-x86_64-xsmall-reduced.txt
  - eval/baseline/own-aarch64-xsmall-reduced-qemu.txt
---

# T003 — 評価コマンドで自前のランタイムを測る — --runtime と --kernel、黄金のスコアのハッシュ（温かい・冷たい）、長さの保留の数、x86_64 と qemu-aarch64 で同じハッシュ

## Context

The evaluation command (`crates/eval`, M004) replays typed UD GSD lines through `InputMachine` + `Engine` and prints a report whose comparable part (after the header, up to `== latency ==`) is byte-identical between runs; `--compare` reruns a recorded report's `args:` and diffs that part. M005 SC1 needs a golden score-dump hash for the own runtime (T001, behind T002's seam) that is equal across runs, SIMD and scalar paths, thread counts, warm and cold cache, and x86_64 versus Nix qemu-aarch64 on the reduced subset (SYNTHESIS § Cross-ISA identity, § aarch64 test environment). The header's `feature path:` today mirrors sweet-zenz's dispatch (`crates/eval/src/machine.rs`) and must name the own runtime's selected path instead. Build plan repair (owner ruling 「計画を直して測定は後で（推奨）」): the latency runs (old-scorer re-measure and the own runtime's first p95) are no longer part of this task; they move to T004, after a speed-up step, because the own runtime measured about 15x slower than sweet-zenz on the reduced run. This task's work was already implemented once and is preserved at the git ref `refs/gsd-preserve/T003-wip` (commit c0052b4, parent facc1e1; see the Log for its evidence: hash `bfceb4f8fd0daa2f` equal over two runs, scalar vs avx2, threads 1 vs 8, warm vs cold and under qemu-aarch64). Read INTENT.md (SC1, E1–E4, N1, N4) and `.project/LESSONS.md` (measured quantities stay in `== latency ==`).

## Approach

- Start by applying the preserved work onto this task's base: `git diff facc1e1 refs/gsd-preserve/T003-wip | git apply` (if a hunk does not apply, apply the rest and redo that hunk by hand from the preserved commit). Keep it unless this contract requires a change. The two committed reduced reports in it may be kept only if a fresh run of this task's tree reproduces them (`--compare` identical, same `score-dump hash:`); otherwise regenerate them.
- Keep the M004 report and `--compare` contract: sweet-zenz reports must stay byte-identical in the comparable part to `eval/baseline/x86_64-xsmall-reduced.txt` and the other M004 baselines (only the header may gain lines). Everything own-runtime-specific appears only in own-runtime reports. OS-measured quantities (timing, RSS) stay in `== latency ==`; the hashes and counts are in the compared part (LESSONS 004).
- Wire the runtime through `Engine::load_with` (T002) in `crates/eval/src/replay.rs` and the latency passes; `--threads` keeps pinning the CPU affinity first and is also the own runtime's thread count. `ZENZ_POOL_CAP` and the `avx2+fma|generic` mirror stay for sweet-zenz until T006.
- Golden hash (`crates/eval/src/golden.rs`): turn the engine's score log on for the quality passes, encode per the contract, and compute the cold-prefill hash by re-scoring the recorded entries on a separately loaded own `Runtime` with `clear_cache()` before each call. `crates/eval/tests/golden.rs` pins the encoding on hand-built `ScoreCall`s (a hand-computed FNV-1a value, `TooLong` encoding, order sensitivity) and the `--compare` runtime rule (no `runtime:` line → sweet-zenz).
- E1 (held-out): `crates/eval/tests/golden_bits.rs` loads the pinned xsmall model from `FLUENTIM_TEST_ASSETS` (panics when unset) and scores a fixed prompt set (conversion-context and homophone prompts, several candidates each, a shared prefix then a cold call) through `fluentim_runtime::Runtime` with `KernelChoice::Scalar` and `Auto`, threads 1 and 8, comparing `f32::to_bits` of every score.
- Cross-ISA: build `.#eval-aarch64` and run the own runtime's reduced subset under qemu (the preserved run took 2 h 29 min). This task does not change `crates/runtime/src`: the preserved run already showed the same hash on x86_64 and qemu-aarch64 with `libm`. If a fresh run disagrees, stop with NEEDS-ORCHESTRATOR (the runtime fix is then a plan change); never relax the test or shrink the subset (its sizes are fixed by the M004 baselines). If the qemu run looks to exceed about 3 hours, stop with NEEDS-ORCHESTRATOR.
- No latency measurement here and no owner question about the Windows VM: do not run `--latency-passes` other than 0, and commit no full-subset latency report (T004 measures the own full report and the re-measured sweet-zenz report). No performance work in `crates/runtime` (T004).
- Commit the two reduced reports exactly as printed (stdout, unedited). `docs/evaluation.md` (Japanese, like the rest): `--runtime`, `--kernel`, the `runtime:` header line, the own-runtime feature paths, `length-bound holds:`, the `== golden ==` section and its hash definition, the cold-prefill check, and the two reduced baseline files and how they were produced. Describe only files that exist at this commit: the preserved docs also describe the own full-subset latency report, the re-measured sweet-zenz report and the quiet-host re-measure; drop those rows, commands and the re-measure paragraph here (T004 adds them when it measures).

## Interface contract

- Crate `fluentim-runtime` (lib `fluentim_runtime`) at `crates/runtime`, a workspace member; dependencies only from crates already in `Cargo.lock` plus `libm` 0.2.16.
- `pub struct Options { pub threads: usize, pub kernel: KernelChoice }`; `Default`: `threads` = `std::thread::available_parallelism()` clamped to 1..=8, `kernel` = `KernelChoice::Auto`; `threads == 0` is treated as 1.
- `pub enum KernelChoice { Auto, Scalar }`; `pub enum Kernel { Scalar, Avx2, Neon }` with `pub fn label(self) -> &'static str` returning `scalar`, `avx2` or `neon`. `Auto` selects `Avx2` on x86_64 when AVX2 is detected at run time, `Neon` on aarch64, otherwise `Scalar`. Both derive Clone, Copy, Debug, PartialEq, Eq.
- `pub enum Family { Context, Homophone }` (Clone, Copy, Debug, PartialEq, Eq, Hash): each family has its own KV slot(s); `Context` for conversion-context prompts (with or without left context, including the unconstrained detect scoring), `Homophone` for the context-free homophone prompts.
- `pub enum Scored { Scores(Vec<f32>), TooLong { tokens: usize } }` (Clone, Debug, PartialEq). `Scores`: one value per candidate in input order, the natural-log probability of the candidate's tokens followed by the end-of-sequence token, given the prompt (the quantity `sweet_zenz::Zenz::score` returns). `TooLong`: prompt tokens + the longest candidate's tokens > `n_positions`; `tokens` is that sum. An empty candidate list gives `Scores(vec![])`.
- `pub struct Runtime` (`Send`): `pub fn load(model_dir: &std::path::Path, opts: Options) -> anyhow::Result<Runtime>` (reads `config.json`, `vocab.json`, `merges.txt`, `model.safetensors` unmodified from a Hugging Face style directory; zenz-v3.1-xsmall and zenz-v3.1-small); `pub fn kernel(&self) -> Kernel`; `pub fn n_positions(&self) -> usize`; `pub fn encode(&self, text: &str) -> Vec<u32>`; `pub fn score(&mut self, family: Family, prompt: &str, candidates: &[String]) -> Scored`; `pub fn clear_cache(&mut self)` (drops every KV slot; the next `score` is a cold prefill).
- `pub fn prompt(reading: &str, left_context: &str) -> String`: byte for byte the conversion-context prompt `sweet_zenz::Zenz::prompt` builds — `[U+EE02 + the last 40 characters of the left context with spaces → U+3000 and CR/LF dropped, omitted when empty] U+EE00 + the reading with hiragana → katakana, space → U+3000, CR/LF dropped + U+EE01`. Candidates are normalized the same way (space → U+3000, CR/LF dropped) before tokenizing.
- Determinism: for one model, `score` returns bit-identical values for the same (family, prompt, candidates) whatever `Options.threads`, `KernelChoice`, ISA (x86_64, aarch64) and cache state (warm prefix or cold prefill).
- `fluentim_rule::ScorerKind { SweetZenz, Own }` (Clone, Copy, Debug, PartialEq, Eq) with `pub const DEFAULT: ScorerKind` (`SweetZenz` until T005 sets it to `Own`), `pub fn key(self) -> &'static str` (`sweet-zenz` or `own`) and `pub fn parse(s: &str) -> Option<ScorerKind>`.
- `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, scorer: ScorerKind, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; `Engine::load(dict, model, opts)` keeps its signature and equals `load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())`; `runtime` is ignored for `SweetZenz`. `Engine::scorer(&self) -> ScorerKind`; `Engine::kernel(&self) -> Option<fluentim_runtime::Kernel>` (`None` for `SweetZenz`).
- Score log: `Engine::set_score_log(&mut self, on: bool)` (off by default; turning it off clears it) and `Engine::take_score_log(&mut self) -> Vec<ScoreCall>` (drains, in call order); `pub struct ScoreCall { pub family: fluentim_runtime::Family, pub prompt: String, pub candidates: Vec<String>, pub scored: fluentim_runtime::Scored }` (Clone, Debug, PartialEq): one entry per scorer call actually made (memo hits are not logged); sweet-zenz calls log `Scored::Scores`. `ScorerKind` and `ScoreCall` are re-exported from the crate root.
- Length bound: `Response` gains `pub length_bound: bool`, true when a scoring of that judgment returned `Scored::TooLong`; `HoldReason` gains the last variant `LengthBound`, and `hold_reasons` gives every segment of a `length_bound` response exactly `[HoldReason::LengthBound]`.
- Evaluation CLI: `fluentim-eval` gains `--runtime own|sweet-zenz` (default `fluentim_rule::ScorerKind::DEFAULT`) and `--kernel auto|scalar` (default `auto`; `--kernel scalar` with the sweet-zenz runtime is a usage error, exit 2). The own runtime gets `fluentim_runtime::Options { threads: <--threads>, kernel }`. The canonical `args:` value is the M004 form followed by ` --kernel <auto|scalar>`; `--runtime` is not part of `args:`.
- Report header: a line `runtime: own|sweet-zenz` right after `emulation:`; `feature path:` is the loaded own runtime's `Kernel::label()` (`avx2`, `neon` or `scalar`) and stays the M004 `avx2+fma|generic` mirror for sweet-zenz.
- `--compare <file>` reruns with the file's `args:` and the runtime its `runtime:` header line names; a header without a `runtime:` line means `sweet-zenz` (every M004 baseline). Sweet-zenz reports stay byte-identical to the M004 baselines in the comparable part.
- Own-runtime reports only: `== typing ==` ends with the line `length-bound holds: <n>` (typing-replay judgments whose `Response.length_bound` is true), and a `== golden ==` section follows `== distributions ==` (before `== latency ==`, so it is compared) with exactly the lines `score calls: <n>`, `too-long calls: <n>`, `score-dump hash: <16 lowercase hex digits>`, `cold-prefill hash: <16 lowercase hex digits>`.
- Hash: 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3) over the score-log entries of the quality sections (typing replay, AJIMEE, Mozc) in call order; per entry one byte family (0 `Context`, 1 `Homophone`), u32 LE byte length then the UTF-8 bytes of the prompt, u32 LE candidate count, per candidate u32 LE byte length then its UTF-8 bytes, then for `Scores` each value's `f32::to_bits()` as u32 LE, for `TooLong` the u32 0xFFFFFFFF followed by `tokens` as u32 LE. `cold-prefill hash` encodes the same entries re-scored in the same order on a separately loaded own `Runtime` with `clear_cache()` before every call.
- Committed reduced reports (stdout of the command, unedited): `eval/baseline/own-x86_64-xsmall-reduced.txt` (`--runtime own --subset reduced --latency-passes 0`) and `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (eval-aarch64, `--runtime own --subset reduced --latency-passes 0`); their `score-dump hash:` lines are equal.

## Intent coverage

- SC1

## Acceptance criteria

1. (SC1) Run against the own runtime, the evaluation command prints the same `score-dump hash:` line across two runs, with `--kernel scalar` and `auto` (AVX2), with `--threads 1` and `8`, equal to its own `cold-prefill hash:` (warm versus cold), and on x86_64 and under qemu-aarch64 (`feature path: neon`) on the reduced subset.
2. (E1, held-out) `crates/eval/tests/golden_bits.rs` pins the ruling "The golden hash is computed over the exact f32 bit patterns of every candidate score (not rounded text) in a fixed iteration order; pinned by a runtime test that scores a fixed prompt set on the scalar and SIMD paths and compares bits": it compares `f32::to_bits` of every score between `KernelChoice::Scalar` and `Auto` (and threads 1 and 8) on the pinned model.
3. Sweet-zenz reports are unchanged: `--compare eval/baseline/x86_64-xsmall-reduced.txt` prints `compare: identical`.
4. Own-runtime reports carry `runtime: own`, the runtime's own `feature path:`, `length-bound holds: <n>` and the `== golden ==` section; the two reduced reports are committed and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` prints `compare: identical`.
5. `docs/evaluation.md` documents the new options, lines, section and the two reduced files, and describes no latency report that this commit does not contain; no `crates/runtime` file changes and no latency report is committed.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/golden_bits.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-runtime -p fluentim-eval && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 > "$t/a.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 > "$t/b.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 --kernel scalar > "$t/s.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 --threads 1 > "$t/1.txt" && cat "$t/a.txt" && h=$(grep -E '^score-dump hash: [0-9a-f]{16}$' "$t/a.txt") && grep -qx "cold-prefill hash: ${h#score-dump hash: }" "$t/a.txt" && cmp <(sed '1,/^== data ==$/d' "$t/a.txt") <(sed '1,/^== data ==$/d' "$t/b.txt") && grep -qx "$h" "$t/s.txt" && grep -qx "$h" "$t/1.txt" && grep -qx 'feature path: scalar' "$t/s.txt" && grep -qx 'feature path: avx2' "$t/a.txt" && grep -qx 'runtime: own' "$t/a.txt" && grep -Eq '^length-bound holds: [0-9]+$' "$t/a.txt" && grep -qx '== golden ==' "$t/a.txt" && grep -qx "$h" eval/baseline/own-x86_64-xsmall-reduced.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && ea=$(nix build .#eval-aarch64 --no-link --print-out-paths) && unshare -rn "$ea/bin/fluentim-eval-aarch64" --runtime own --subset reduced --latency-passes 0 > "$t/arm.txt" && grep -qx "$h" "$t/arm.txt" && grep -qx 'feature path: neon' "$t/arm.txt" && grep -qx 'emulation: qemu-aarch64' "$t/arm.txt" && grep -qx "$h" eval/baseline/own-aarch64-xsmall-reduced-qemu.txt && for w in '--runtime' '--kernel' 'score-dump hash' 'cold-prefill hash' 'length-bound holds' 'own-aarch64-xsmall-reduced-qemu.txt'; do grep -qF -- "$w" docs/evaluation.md || exit 1; done && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
- 2026-12-12 — build_T003 (coder): implemented `--runtime own|sweet-zenz` and `--kernel auto|scalar` (usage error exit 2 for `--kernel scalar` with sweet-zenz; `args:` gains ` --kernel <auto|scalar>`), header `runtime:` line after `emulation:`, own `feature path:` = loaded `Kernel::label()`, `--compare` reruns with the header's runtime (none → sweet-zenz), own-only `length-bound holds:` (counted in `stats::Recording`) and `== golden ==` (`crates/eval/src/golden.rs`: FNV-1a over the score log of typing/AJIMEE/Mozc, cold-prefill re-score on a separately loaded `Runtime` with `clear_cache()` per call); tests `crates/eval/tests/golden.rs` (hand-computed FNV values, TooLong encoding, order, compare runtime rule) and `crates/eval/tests/golden_bits.rs` (E1: scalar/auto × threads 1/8 bits); docs/evaluation.md updated. No change in `crates/runtime/src`.
- 2026-12-12 — build_T003: evidence (binaries from `nix build .#eval` / `.#eval-aarch64` of base + this patch, rev facc1e1…-dirty): own reduced x86_64 two runs comparable part identical; `--kernel scalar` (`feature path: scalar`) and `--threads 1` give the same `score-dump hash: bfceb4f8fd0daa2f`, equal to `cold-prefill hash`; qemu-aarch64 (`feature path: neon`) gives the same hash and a byte-identical comparable part (run took 2 h 29 min, 12:32–15:01); `--compare eval/baseline/x86_64-xsmall-reduced.txt` → `compare: identical`; `cargo test -p fluentim-runtime -p fluentim-eval` pass; strict-generated privacy check ok. Committed `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (stdout unedited). Observation: the own runtime is much slower than sweet-zenz (own reduced run 3 min 46 s vs sweet-zenz reduced compare 15 s), so the own full latency run is expected to take several hours.
- 2026-12-12 — build_T003: NEEDS-ORCHESTRATOR: the owner must stop the unrelated Windows VM (and other heavy work) for the latency runs — readings: (a) stopped, proceed; (b) not now, wait. (At 15:01 no `qemu-system-x86*` process was visible to `pgrep`; the owner's answer is still required. Expected duration on the quiet host: sweet-zenz full with 3 latency passes as in M004, then own full with 3 latency passes, estimated 3–5 hours.)
- 2026-12-12 — Orchestrator answer: owner ruling 「計画を直して測定は後で（推奨）」 — the latency runs leave T003 and move after a speed-up step; documented plan defect, build plan repair (build-recovery.md). The coder's uncommitted work is preserved at `refs/gsd-preserve/T003-wip` (c0052b4ebfde451ea90b07b424ce54248552e3ce, parent facc1e1) and `~/.gsd-path/preserve/fluentim-M005-T003-wip.patch`; the repaired task reuses it. Separate owner ruling for the next milestone boundary: aarch64 leaves the program target (「そもそもターゲットに設定したのがうっかりだなこれは」 / 「ターゲットになんとなくつっこんだ俺のうっかりなのよこれは」); M005 SC1 stays as approved.
- 2026-12-12 — plan build-repair (planner): contract rewritten — latency runs, the owner's VM question, `eval/baseline/own-x86_64-xsmall.txt`, `eval/baseline/x86_64-xsmall-remeasured.txt` and `crates/runtime/src` removed from this task (moved to T004, speed-up then measurement); title and file renamed from `T003-eval-golden-hash-latency.md`; the coder starts from `refs/gsd-preserve/T003-wip`.
- 2026-12-12 — build_T003 (coder, repaired contract): applied `git diff facc1e1 refs/gsd-preserve/T003-wip` onto base fc3b39d cleanly (no product diff between facc1e1 and fc3b39d). Removed from `docs/evaluation.md` the rows, commands and re-measure paragraph for `eval/baseline/own-x86_64-xsmall.txt`, `eval/baseline/x86_64-xsmall-remeasured.txt` and the quiet-host latency re-measure (T004); the section is now 「自前のランタイムの基準」 with only the two reduced files. Code kept as preserved (latency passes only wired to `Engine::load_with`/`--threads`; no latency report committed; no `crates/runtime` change). Both reduced reports kept unchanged: the fresh run reproduces them (`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → identical, qemu-aarch64 run gives the same `score-dump hash: bfceb4f8fd0daa2f`).
- 2026-12-12 — build_T003: Verify (`dispatch_driver.py verify --task-id T003`, coder check, not evidence) → status pass, exit 0: cargo tests of fluentim-runtime and fluentim-eval ok; own reduced x86_64 `feature path: avx2`, `runtime: own`, `length-bound holds: 0`, `score calls: 2160`, `too-long calls: 0`, `score-dump hash: bfceb4f8fd0daa2f` = `cold-prefill hash`; two runs, `--kernel scalar`, `--threads 1` and qemu-aarch64 (`feature path: neon`) same hash; both `--compare` identical; check-privacy すべて ok.
- 2026-12-12 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t003-verify' is dirty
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
