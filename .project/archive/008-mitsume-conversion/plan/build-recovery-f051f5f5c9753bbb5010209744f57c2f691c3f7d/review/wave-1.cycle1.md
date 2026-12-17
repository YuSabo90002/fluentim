# Review — wave 1, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 3

Inspection mode: immutable patch. Supplied checkout is the review base `85d61ad3928544e43d84bf3f35d31a641023d9f3` (report-write authority only). Identity proofs: `git rev-parse a9587bf^` = `75210e697bb33403c71da6da0a15df1b4286aeeb` (T001 base), `git rev-parse e452dc3^` = `6b885b97c2fc2b45974923d7d0b4331487fb1e4a` (T002 base), `git rev-parse 64b36c3^` = `5e3c042e42422a58509da37b895564985549a42d` (T003 base); full T003 landing `64b36c321b98fc48d8ef779438ba802d0606e5da`. After each landing only `build: record … verify ledger` commits touch the tree (`.project/build/verify-ledger.jsonl`), so every product file judged at the review base has the landing commit's blob. Verify evidence: `.project/build/verify-ledger.jsonl` entries (schema v2, `result: pass`, `exit_code: 0`, isolated sidecars `task-t00N-verify` at the recorded bases) plus each task Log. No task Verify was re-run; checks below are `git show`/`git diff`, `grep`, `cmp`, `nm`, `nix-store -qR` on the already-built store outputs named in the T003 evidence (`/nix/store/qfr5caqlgw182rr7lcqpxqy924irlf6d-fluentim-0.1.0`).

## T001 — Mitsume を fluentim-mitsume クレートに移し、英語の綴りを区切りにして残りの読みを公開の convert で変換できること・IME のスレッド数での繰り返し・1 と 8 スレッドの結果・未知語の信号を確かめる: pass

- ✅ T001/AC1 — `crates/mitsume/src/lib.rs` holds `Mitsume`/`Converted`/`MitsumeSegment`/`DagEdge`/`cpu_features`/`THREADS_ENV`/`BUNDLE_FILES`, `crates/mitsume/src/judge.rs` the M006 judge; `git show a9587bf` shows `crates/eval/tests/mitsume_engine.rs` renamed to `crates/mitsume/tests/engine.rs` (same assertions plus `unknown` in `bits` and a new `unknown_word_signal` test) and the four judge tests of `crates/eval/tests/mitsume_judge.rs` moved to `crates/mitsume/tests/judge.rs` (diff of the moved bodies: only the local `mitsume_bundle()` helper and the new `unknown` field). The eval file keeps only the `--engine mitsume` CLI/`--compare` tests, which need `fluentim-eval` (a dependency cycle otherwise) — accepted as the move of the judge tests. Recorded isolated Verify (ledger, commit `a9587bf…`, exit 0) includes both `--compare … | grep -qx 'compare: identical'` steps.
- ✅ T001/AC2 — `crates/mitsume/tests/stretch.rs` uses only `fluentim_mitsume::{Converted, Mitsume}` and `Mitsume::convert` (stretch before `test`, `あたらしい`/`KeyBoard`/`をかいました` with the extended left context `私は` + first surface + `KeyBoard`, repeated twice bit-identically); `Mitsume::convert` calls `self.rt.convert(context, reading, k)` (`crates/mitsume/src/lib.rs:170-175`); `grep -rn open_keys crates/mitsume/src` has zero matches (re-checked at the review base; Verify's `! grep -rn 'open_keys' crates/mitsume/src` passed in the recorded run); `docs/m008-mitsume.md` has the exact line `English path (spellings as own segments, remaining reading by public convert): yes`, the public items used with source lines, and C9 quoted verbatim.
- ✅ T001/AC3 — `crates/mitsume/tests/repeat.rs` (24 readings, other readings, again, plus a second fresh engine, at `ime_threads()`) passed in the recorded `cargo test -p fluentim-mitsume`; doc lines `repeat at IME threads: identical` and `quality threads 1 vs 8 (reduced result hash): equal` (both `0dfff88400b45175`); the recorded Verify recomputed `h8` from a fresh `--quality-threads 8` run and grep-matched the `equal` branch; the zenz `--quality-threads 8` exit-2 step passed.
- ✅ T001/AC4 — `docs/m008-mitsume.md` records `unknown-word signal: yes` with source lines (`Engine::user_lattice` engine.rs:1293–1300, `KIND_PASS` lexicon.rs:29, `pass_only` engine.rs:317–319); `MitsumeSegment.unknown` is `Some` only when the public `user_lattice` edges match the conversion's (`PassThrough::new`/`all`, `crates/mitsume/src/lib.rs:211-233`), else `None`; `hash_call` does not hash it (compare identical).
- ✅ T001/AC5 — `git show --stat a9587bf`: no path under `crates/fcitx5`, `nix/`, `flake.nix`, or any threshold/default constant changed.
- ✅ T001/IF1 — crate `fluentim-mitsume` (`crates/mitsume/Cargo.toml`: lib `fluentim_mitsume`, deps `anyhow`, `fluentim-rule`, `mitsume-ggml`/`mitsume-core` git rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`).
- ✅ T001/IF2 — `THREADS_ENV = "MITSUME_GGML_THREADS"` and `BUNDLE_FILES` (four names) at `crates/mitsume/src/lib.rs:25,31`.
- ✅ T001/IF3 — `ime_threads()` = `available_parallelism()` clamped to `1..=IME_THREADS_MAX` (8), 1 when unknown (`crates/mitsume/src/lib.rs:38-40`).
- ✅ T001/IF4 — `cpu_features()` moved unchanged (`crates/mitsume/src/lib.rs:55`).
- ✅ T001/IF5 — `Mitsume::{open, backend, has_english, convert}` present; `convert` is the only conversion entry and wraps `GgmlRuntime::convert`; `assert_send` keeps `Mitsume: Send` (`crates/mitsume/src/lib.rs:150-200,268-272`).
- ✅ T001/IF6 — `Converted`, `MitsumeSegment { start, end, surface, alternatives, unknown: Option<bool> }`, `DagEdge` as specified (used by `tests/engine.rs`/`stretch.rs` equality).
- ✅ T001/IF7 — `pub mod judge` with `MitsumeJudge`, `hash_call`, `segment_views`, `segment_views_by`, `Converter`, `ConvertJudge`, `MitsumeConfidence`; `hash_call` does not hash `unknown`; both baselines `compare: identical` in the recorded Verify.
- ✅ T001/IF8 — `--quality-threads` in `crates/eval/src/cli.rs` (Verify: zenz exit 2; `args:` only when not 1 per `docs/evaluation.md` and the eval CLI tests `quality_threads_is_mitsume_only_and_in_args_unless_one`, `compare_reads_quality_threads_from_args_and_one_without`).
- ✅ T001/IF9 — `crates/eval/src/mitsume.rs` keeps `default_bundle_dir`/`engine_commit`/`model_revision` plus re-exports; `crates/eval/src/mitsume_judge.rs` is `pub use fluentim_mitsume::judge::*`.
- ✅ N2 (learning veto, checked as directed for this crate) — `grep -rnE 'open_keys|convert_live|record_input|set_history_items|set_user_lexicon|add_extra_dict|\.commit\('` over `crates/mitsume/src`, `crates/fcitx5`, `crates/eval/src`: no call; the only engine entry points are `GgmlRuntime::open`/`convert` and the read-only queries `segment_candidates`, `user_lattice` (returns the lattice; feeds nothing).
- ✅ No mitsume-engine source copied or patched — the crate depends on the pinned git rev only; the duplicated `Fnv1a` and moved `match_marginals` are fluentim's own M006 code.

Warnings (non-blocking):
- `match_marginals` moved from `crates/eval/src/cutoff.rs` into `crates/mitsume/src/judge.rs:238` beyond the Approach's "cutoff.rs … change only their import paths if the move needs it". Judged not a contract deviation: the moved `MitsumeJudge` (`MitsumeConfidence::Marginal`) called `crate::cutoff::match_marginals` at base (`crates/eval/src/mitsume_judge.rs:174` at `75210e6`), and `fluentim-mitsume` cannot depend on `fluentim-eval`, so the move needed it; the body is byte-identical, `fluentim_eval::cutoff::match_marginals` stays as a `pub use` re-export, `cutoff.rs` is in T001's files, and both baselines still `compare: identical`.
- The judge carries its own `Fnv1a` (same FNV constants as `golden::Fnv1a`); hash definition preserved by the identical compares.
- Coder Log process note: an accidental `git rm --cached crates/eval/tests/mitsume_engine.rs` was undone with `git restore --staged`; the landed commit shows only the intended rename, so no effect on the product.
- `crates/eval/tests/mitsume_judge.rs` (the new `--quality-threads` CLI tests) is not run by T001's Verify (only `cutoff_curves`, `cutoff_marginal`, `report_determinism` of fluentim-eval); the project Verify's `cargo test --workspace` covers it.

Contract violations (blocking):
- none — all changed paths are in T001's `files` plus its task file; the task file diff changes only `status`, `agent`, `base` and appends Log entries.

## T002 — english.dat を SCOWL の一覧から mitsume-english で全語共通の固定の頻度で Nix の中で作り、2 回の構築が同じバイトになることを確かめ、作り直しのコマンドと「IME では使わない」ことを書く: pass

- ✅ T002/AC1 — `nix/mitsume.nix`: `englishCount = 50;` with the C9 comment, `englishTool` = `buildRustPackage` of `mitsume-tools --bin mitsume-english` from the fixed-output `engineSrc` with `cargoLock.lockFile = "${engineSrc}/Cargo.lock"` (no unpinned fetch), `englishDat` writes every non-empty non-`#` line of `crates/input/src/english_words.txt` (via `builtins.path`) as word TAB 50 and runs `mitsume-english --dictionary <pinned lexicon.dict>`; recorded Verify (ledger, commit `e452dc3…`, exit 0) ran `nix build .#mitsume-english-dat --rebuild` ("checking outputs of …mitsume-english-dat-2eb5023.drv") and found header `mitsume-english 1`.
- ✅ T002/AC2 — `flake.nix` adds only `mitsume-english-dat = mitsume.englishDat`; no `mitsume-english-dat-c` package (Verify grep).
- ✅ T002/AC3 — README section `english.dat（Mitsume の英語ファイル）` names `englishCount` (50), says the IME does not use it (C9), gives `nix build .#mitsume-english-dat --rebuild` and the `cmp` against `share/fluentim/mitsume-v1-nano/english.dat`; `git ls-files '*english.dat'` is empty at the review base.
- ✅ T002/IF1 — `nix/mitsume.nix` exports `englishCount`, `englishTool`, `englishDat`; `$out` holds only `english.dat` (`/nix/store/800zrxrj9ivvwqxppvrk0apc8gab1gq1-mitsume-english-dat-2eb5023`).
- ✅ N3 for this stage — the pinned `lexicon.dict` is only read as `--dictionary`; no Mozc/SudachiDict/Mitsume data is rebuilt.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none — changed paths `nix/mitsume.nix`, `flake.nix`, `README.md` plus the task file (status/agent/base and Log only).

## T003 — 固定版の Mitsume（ggml を含む）を fcitx5 addon に静的にリンクして converter = mitsume で選べるようにし、束・english.dat・使用許諾の表示を入れ、check-ime-free を推論ライブラリの検査に置き換える: pass

- ✅ T003/AC1 — recorded Verify (ledger, commit `64b36c321b98…`, exit 0) printed `check-inference-libs: ok`; `scripts/check-ime-free.sh` deleted; `scripts/check-inference-libs.sh` checks Cargo.lock names and the pinned source of `mitsume-ggml`/`mitsume-core`, the closure, `cargo tree -p sweet-fcitx5`, and `nm`/`nm -D` of `fluentim.so`, tool failures fail. Independent read-only check on the built output: `nix-store -qR` = glibc, gcc libs, libidn2, libunistring and fluentim only (no ggml/llama/onnx/tract/candle path); `nm fluentim.so | grep -c ggml_` = 1515 (static), `nm -D` exports no ggml symbol; the only case-insensitive `tract` hit is Rust std's `as_abstract_name`, which the script's word-boundary pattern correctly excludes.
- ✅ T003/AC2 — recorded harness output: `ALL PASSED` including the new scene's load line `fluentim: mitsume-v1-nano loaded from /nix/store/qfr5…-fluentim-0.1.0/share/fluentim/mitsume-v1-nano (threads: 8; english.dat: yes)`; `Converter::Sweet` is `#[default]` and `DEFAULT_LINE` changes only by `converter = sweet, `; other harness checks unchanged in the diff (only additions plus the `unset … FLUENTIM_MITSUME` line).
- ✅ T003/AC3 — on the built output: the four bundle files `cmp`-identical to `.#mitsume-v1-nano` (`/nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693`), `english.dat` `cmp`-identical to `.#mitsume-english-dat`; `licenses/` has `mitsume-engine.txt` (Apache License 2.0), `mitsume-v1-nano.txt` (repo, revision, Apache-2.0, "installed unmodified", english.dat from SCOWL with count 50, "The IME does not use it"), `mitsume-single-kanji.txt` (Mozc BSD-3-Clause), `mitsume-signs.txt` (Unicode License v3), `ggml.txt` (MIT); recorded `check-nix-output: ok`, `provenance: ok`, `privacy: ok`.
- ✅ T003/AC4 — `crates/fcitx5/tests/worker.rs:457` `e6_judge_calls_never_overlap_across_a_replace` asserts max concurrency 1, call intervals ordered, and only the new judge after the swap; `crates/fcitx5/tests/config_txt.rs` adds `converter_key_sits_right_before_zenz_model`, `converter_reads_sweet_and_mitsume`, `invalid_converter_falls_back_to_sweet_with_one_warning`, `mitsume_without_threshold_line_uses_the_mitsume_threshold`; existing assertions only adjusted for the new key (line 12→13, 16→17 keys), none removed; recorded `cargo test -p sweet-fcitx5` all `test result: ok`.
- ✅ T003/AC5 — the recorded Verify ends with both `--compare … | grep -qx 'compare: identical'` steps, exit 0.
- ✅ T003/IF1 — installed bundle layout as above (five files, no extras per `check-nix-output.sh`).
- ✅ T003/IF2 — five notices installed beside the existing ones.
- ✅ T003/IF3 — `config.txt` key `converter` in `KEYS` right before `zenz_model`; `pub enum Converter { Sweet, Mitsume }` with `key()`, `Settings.converter`, `pub const MITSUME_THRESHOLD_NATS: f64 = 2.0` re-exported at the crate root (`crates/fcitx5/src/lib.rs` `pub use config::{Converter, …, MITSUME_THRESHOLD_NATS, …}`); no valid `threshold_nats` line with `mitsume` gives 2.0 (`parse_config`).
- ✅ T003/IF4 — log lines exactly `fluentim: mitsume-v1-nano loaded from {dir} (threads: {n}; english.dat: yes|no)` and `fluentim: mitsume-v1-nano not found` (`load_mitsume`).
- ✅ T003/IF5 — `scripts/check-inference-libs.sh` prints `check-inference-libs: ok`/exit 0, `NG` lines/exit 1, usage exit 2.
- ✅ T003/IF6 — private `fn mitsume_judge(dir: &Path)` in `crates/fcitx5/src/lib.rs` opens at `ime_threads()` without converting, for T005 to replace.
- ✅ T003/IF7 — `nix/mitsume.nix` still exports `englishCount` (50) and `englishDat`; flake `mitsume-english-dat` unchanged by T003 (its `flake.nix` diff only adds `cmake` to the import and comments/cflags).
- ✅ N2 (judgment, learning veto; recorded here for the IME surface introduced by this wave) — the addon reaches Mitsume only through `MitsumeJudge` → `Mitsume::convert` → `GgmlRuntime::convert`; no `record_input`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `convert_live`, `open_keys` or commit call anywhere in `crates/fcitx5` or `crates/mitsume/src`; the new code writes no file (only `eprintln!` of paths/thread count).
- ✅ No mitsume-engine copy or patch — `nix/package.nix`/`nix/mitsume.nix` only symlink the pinned `ggmlSrc` where mitsume-ggml's CMake expects it and set CFLAGS; no `patches`, `substituteInPlace` or vendored engine source; ggml is built by mitsume-ggml's own `build.rs` at the pinned rev.

Warnings (non-blocking):
- The closure gains only gcc's libstdc++/libgcc (needed by ggml's C++); README states the new AVX2/FMA/F16C CPU requirement.

Contract violations (blocking):
- none — all 22 changed paths are in T003's `files` plus its task file (status/agent/base and Log only).

## Intent coverage

### SC7 — The IME's run-time path links no external inference library other than the pinned mitsume-engine (with its ggml) permitted by the 2026-12-16 charter correction.: pass
- ✅ E10 (absence check; search space `Cargo.lock` and the `.#fluentim` closure): recorded `check-inference-libs: ok` on `/nix/store/qfr5caqlgw182rr7lcqpxqy924irlf6d-fluentim-0.1.0`; `Cargo.lock` at the review base has `mitsume-ggml`/`mitsume-core` only from `git+https://github.com/sizumita/mitsume-engine?rev=2eb502377e1b4fcb04fdd3fa20f801dca2b86772` and no candle/onnxruntime/ort/llama/tract package; closure (re-listed read-only) has no ggml or other inference store path; ggml is statically inside `fluentim.so` (1515 `ggml_` symbols, none exported).
- ✅ N9 (criterion SC7): one pinned engine revision via fixed-output `fetchgit` (`nix/mitsume.nix`), bundle files by fixed-output `fetchurl` with SHA-256, `english.dat` built offline from that source; the addon only opens a local bundle directory (`mitsume_paths`), nothing is downloaded at build or run time.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T001 moved `match_marginals` into `fluentim_mitsume::judge` (required by the crate move; body identical, re-exported from `cutoff.rs`, baselines identical) — accepted, not a deviation.
