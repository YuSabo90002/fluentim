---
id: T001
title: Mitsume を評価の中だけに固定して組み込む — Nix の固定取得、ggml のビルド、1 スレッドで同じ結果、周辺確率に届く、IME には入らない、flake は x86_64 だけ
wave: 1
deps: []
status: done
agent: build_T001
base: 5723505a5631a7c83cb793eaa910e56c10160af6
worktree: null
task_branch: null
files:
  - flake.nix
  - nix/eval.nix
  - nix/package.nix
  - nix/mitsume.nix
  - .cargo/config.toml
  - Cargo.toml
  - Cargo.lock
  - crates/eval/Cargo.toml
  - crates/eval/src/lib.rs
  - crates/eval/src/mitsume.rs
  - crates/eval/src/bin/fluentim-mitsume-probe.rs
  - crates/eval/tests/mitsume_engine.rs
  - crates/eval/tests/support/mod.rs
  - scripts/check-ime-free.sh
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
  - scripts/privacy-allowlist.tsv
---

# T001 — Mitsume を評価の中だけに固定して組み込む — Nix の固定取得、ggml のビルド、1 スレッドで同じ結果、周辺確率に届く、IME には入らない、flake は x86_64 だけ

## Context

M006 measures mitsume-v1-nano (the owner's chosen converter candidate, memo `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md`) against zenz-v3.1-xsmall inside `fluentim-eval` only. The charter correction 2026-12-15 (INTENT C1, "評価だけ先に許可 (推奨)") allows the pinned mitsume-engine with its ggml inside the evaluation crate/command and nowhere else: not in the IME, the C ABI or any installed path (N2, SC6). This task is the wave-1 spike that proves every plan-invalidating assumption before measurement code is written: offline Nix build with fixed-output pins, offline workspace tests, a bit-identical 1-thread run, reachable segment scores and pruned-DAG marginals, AVX2-level ggml kernels, and an IME closure free of mitsume/ggml. It also makes the flake x86_64-linux only (charter correction 2026-12-12, INTENT scope-in "flake's aarch64-linux system and `eval-aarch64` package/app"), because this task restructures `flake.nix` and `nix/eval.nix` anyway and cross-building ggml is not wanted. Read INTENT.md (SC6, E9, N2, Risks, Constraints) and `.project/LESSONS.md` (001: strict privacy check when touching `scripts/check-privacy.sh`; 005: grep allowlists and checks when adding or deleting).

Upstream facts (checked 2026-12-15 via `gh api repos/sizumita/mitsume-engine` and `https://huggingface.co/api/models/sizumita/mitsume-v1-nano`):
- mitsume-engine: `https://github.com/sizumita/mitsume-engine`, Apache-2.0, `main` at `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (pushed 2026-12-14). Workspace crates `mitsume-core` (deps memmap2 0.9, rustc-hash 2, serde_json 1, unicode-normalization 0.1), `mitsume-ggml` (adds serde, libc; lib also built as staticlib/cdylib; bin `mitsume-ggml-eval`), `mitsume-ffi`, `mitsume-tools`; edition 2021. Submodule `third_party/ggml` → `https://github.com/ggml-org/ggml.git` at `4b326040f9303c302abf1ab9703261be2286b167`. The upstream Rust guide recommends a git dependency with the same `rev` for `mitsume-ggml` and `mitsume-core`.
- The `mitsume-ggml` crate's build script runs `cmake` on the crate's `cpp` directory (Ninja when found) and links static `mitsume_ggml_bridge`, `ggml`, `ggml-base`, `ggml-cpu`, `stdc++`, `m`, `pthread`. Its CMake file forces `GGML_NATIVE ON`, `GGML_OPENMP OFF`, static ggml, and adds ggml from `third_party/ggml` three directories above the crate's `cpp` directory — the engine checkout root, not the crate.
- Rust API at that commit: `mitsume_ggml::{GgmlRuntime, RuntimeOptions, DeviceMode, QuantMode}`; `GgmlRuntime::open(dir, RuntimeOptions)` reads `config.json`, `model.safetensors`, `vocab.json`, `lexicon.dict`, and `english.dat` only if present; `RuntimeOptions { device, lm_quant (default Q8_0), n_threads (0 = auto; overridable by env `MITSUME_GGML_THREADS`), use_lm, use_rev, .. }`; `rt.convert(context, reading, limit) -> (Vec<Candidate>, Conversion)`; `rt.backend_summary()`; `rt.engine.segment_candidates(&mut conv, index, k)`. `mitsume_core` `Conversion` exposes `candidate_segments(i) -> Vec<Segment { start, end, edges }>`, `split(i)`, `text(&edges)`, `pruned_dag() -> Option<&PrunedDag { edges, marginals, attn_marginals, protected_homophones, best_path }>`, `fused_marginals() -> Option<&[f32]>`, `edge_info(edge) -> (start, end, &str)` (reading span and surface), `lattice_len()`. `Candidate { text, score, path, english, user, partial, .. }`.
- mitsume-v1-nano: `https://huggingface.co/sizumita/mitsume-v1-nano`, Apache-2.0, revision `439969321d08f1a198bb0ce77cb933d98b35bd3f`; files `config.json` (5399 B), `vocab.json` (51838 B), `lexicon.dict` (157521310 B, LFS sha256 `d4bc2913c05dc6ef3133aea5f803853003175331b14c408ed58cc01d8feec583`), `model.safetensors` (19763268 B, LFS sha256 `1033a6026f485999dbfff62eac9aed7956bcdbcb2ab6f8a6eace09eb7d6f9a79`), `english.dat` (no recorded source; not used).

## Approach

- Pin by commit and hash only: the engine source (with the ggml submodule at the commit the engine commit records) and the four nano files (`config.json`, `vocab.json`, `lexicon.dict`, `model.safetensors`) through Nix fixed-output fetches, in a new `nix/mitsume.nix`. Recommended pins are the two revisions above; a different engine commit is allowed only if the pinned nano bundle does not load with `2eb5023…`, recorded in the Log with the reason. Obtain every hash from the fetch itself (`nix-prefetch-url`, a failing build's "got:" line); never invent one. Do not fetch `english.dat`.
- Expose the bundle as flake output `packages.x86_64-linux.mitsume-v1-nano`, outside `.#fluentim`. `.#eval` bakes the bundle path, the engine commit and the model revision at build time (like `FLUENTIM_EVAL_ASSETS_DIR` in `nix/eval.nix`).
- Wire `mitsume-ggml`/`mitsume-core` into `crates/eval` only. `crates/fcitx5`, `crates/input`, `crates/rule`, `crates/runtime`, `crates/engine`, `crates/log`, `crates/dictc` must not gain them (E9's `cargo tree -p sweet-fcitx5 -e normal`). How the dependency is declared and vendored is your choice, but all of these must hold, and the Log records the chosen mechanism:
  - `nix build .#eval` builds in the sandbox with no network. Expect the cargo vendoring to copy each crate directory alone, so `build.rs`'s `<crate>/../..` root may not contain `third_party/ggml`; provide the pinned ggml source there in the build (for example a pre-build link next to the vendor directory) or another sandbox-safe way. `nix build .#fluentim` must still build: its `importCargoLock` over the shared `Cargo.lock` needs the git dependency's output hash too (`nix/package.nix`), but nothing of Mitsume may reach its outputs.
  - `CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` passes from a fresh worktree on this host, and `cargo tree`/`cargo metadata --locked --offline` (used by `scripts/check-privacy.sh` and `scripts/check-ime-free.sh`) work there. If a git dependency would need a network fetch into `~/.cargo`, make the devShell provide the pinned sources from the Nix store instead (a `.cargo/config.toml` source replacement or devShell variables); do not rely on an earlier online fetch.
- ggml kernels: the built `.#eval` must use ggml's x86_64 AVX2 and FMA (and F16C) CPU kernels, the level zenz's `feature path: avx2` uses, so T006's latency comparison is fair. Nix stdenv may strip `-march=native` (no-native enforcement), which would silently fall back to baseline x86-64; prefer explicit feature flags over native detection. Record the compiled features and `backend_summary()` in the Log. GPU backends stay off (charter veto: CPU only).
- `crates/eval/src/mitsume.rs` wraps the runtime per the Interface contract: CPU device, exactly the requested thread count (refuse to open when `MITSUME_GGML_THREADS` is set, so the environment cannot change results), default quantisation and fusion settings from the bundle's `config.json`, and segment alternatives restricted to full-span lattice candidates (exclude `partial`, signs and single kanji with an empty `path`). Convert Mitsume reading positions to nothing here: spans stay in Unicode scalar (char) indices as Mitsume gives them; byte mapping belongs to T003/T005 (E6).
- `bin/fluentim-mitsume-probe` (in `.#eval`, built from `crates/eval/src/bin/fluentim-mitsume-probe.rs`): opens the baked bundle at 1 thread, prints the engine commit, model revision, `cpu_features()` joined by `+`, then converts a fixed set of at least 8 readings (with and without left context; include long readings and readings with ー, っ, small kana and punctuation) and prints for each: top candidates with score bits (`f32::to_bits` as hex), the best candidate's segments (char spans, surface, alternatives with score bits), the pruned-DAG edge count, `attn_marginal` bits, and how many segments have a DAG edge with equal (start, end, surface); last line `segments matching a dag edge: <a>/<b>`. Plain text, deterministic, nothing timed.
- Spike stop rules (NEEDS-ORCHESTRATOR, Log the evidence): the bundle does not load; `pruned_dag()` is `None` or empty after `convert` at the default settings; fewer than half of the probe's segments match a DAG edge (the SC3 prototype would be mostly E5 zeros); two 1-thread runs differ; the Nix or offline cargo build cannot be made to work without changing a constraint above. Do not patch the engine without an orchestrator answer.
- E9 check `scripts/check-ime-free.sh <out>` (bash, run inside the devShell): search spaces exactly INTENT E9 — `nix-store -qR <out>`, `cargo tree -p sweet-fcitx5 -e normal --locked --offline`, and `nm -D` plus `nm` of `<out>/lib/fcitx5/fluentim.so`; case-insensitive grep for `mitsume` and `ggml`; zero matches in all three prints `check-ime-free: ok` and exits 0; otherwise print every match and exit 1. A tool failure (nm missing, cargo tree failing) is a failure, never a pass; `nm` reporting "no symbols" for a stripped file counts as zero matches only when `nm -D` succeeded.
- Privacy (`scripts/check-privacy.sh` check 5 scans the build scripts and library sources of every external crate reachable from a workspace member): new rows in `scripts/privacy-allowlist.tsv` for `mitsume-ggml`'s `build.rs` (`Command::new` for cmake/ninja) and any other new hit, one row per file/pattern/count with a real reason (build-time only, evaluation only, never in the addon). Change `scripts/check-privacy.sh` and its test only if the check itself must learn something new; if you touch it, the strict run in Verify covers LESSONS 001. Check 4 (no reqwest/ureq/hyper/curl/isahc/eframe in `cargo tree --workspace`) must still pass.
- Flake: `systems` becomes `[ "x86_64-linux" ]`; remove the `eval-aarch64` package and app and the `aarch64Cross`/`qemuUser` branch of `nix/eval.nix`. Do not touch docs or `eval/baseline` (T004 removes the aarch64 baselines and text; T006 documents Mitsume). `crates/runtime`'s NEON kernel source stays (INTENT).
- Keep `.#fluentim` byte-for-byte in behaviour: `scripts/check-nix-output.sh` passes unchanged, the D-Bus harness passes, no IME default changes.
- E9 check script `scripts/check-ime-free.sh <out>`: run inside the devShell from the repository root; exit 0 and the line `check-ime-free: ok` exactly when the E9 search spaces have zero matches; exit 1 with every match otherwise. The flake has no `aarch64-linux` system and no `eval-aarch64` package or app.

## Interface contract

- Mitsume bundle and test variable: flake output `packages.x86_64-linux.mitsume-v1-nano` is a store directory holding exactly `config.json`, `vocab.json`, `lexicon.dict` and `model.safetensors` of `sizumita/mitsume-v1-nano` at the pinned 40-hex revision, each from a fixed-output fetch and unmodified (no `english.dat`); `nix/mitsume.nix` holds the pins (engine commit as 40 hex, engine source hash, model revision as 40 hex, one hash per file); `.#eval` is fluentim-eval built with Mitsume and contains `bin/fluentim-eval` and `bin/fluentim-mitsume-probe`. The environment variable `FLUENTIM_TEST_MITSUME` names the bundle directory (`$(nix build .#mitsume-v1-nano --no-link --print-out-paths)`); a test that needs the model panics with a message naming the variable when it is unset.
- Module `fluentim_eval::mitsume` (file `crates/eval/src/mitsume.rs`): `pub fn default_bundle_dir() -> Option<std::path::PathBuf>` (the bundle path baked into `.#eval`, `None` in other builds); `pub fn engine_commit() -> &'static str` and `pub fn model_revision() -> &'static str` (the baked 40-hex pins, `"unknown"` in other builds); `pub fn cpu_features() -> Vec<&'static str>` (the ggml CPU features compiled in and available on this CPU, lowercase, fixed order, e.g. `["avx", "avx2", "f16c", "fma"]`); `pub struct Mitsume` (`Send`) with `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (CPU only, exactly `threads` ggml threads, `threads == 0` is an error, an error when `MITSUME_GGML_THREADS` is set, a missing file is an error naming it), `pub fn backend(&self) -> String` (`GgmlRuntime::backend_summary()`) and `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (`reading` in hiragana as the IME composes it, `context` the committed left text, may be empty); `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }` (up to `k` whole-reading candidates best first with scores; the segments of candidate 0 in reading order; every pruned-DAG edge in stored order, empty when none); `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)> }` (`start`/`end` in Unicode scalar (char) indices of `reading`; `surface` the segment's text in candidate 0; `alternatives` the segment's full-span candidates from `Engine::segment_candidates` with the neighbouring segments as they are, best first with scores, excluding partial candidates and candidates with an empty path); `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (reading span in char indices and surface from `Conversion::edge_info`, values from `PrunedDag.marginals` / `attn_marginals`). All three structs derive Clone, Debug, PartialEq. Determinism: for one bundle and `threads == 1`, two freshly opened `Mitsume` values given the same sequence of `convert` calls return equal `Converted` values (scores compared by bits).

## Intent coverage

- SC6

## Acceptance criteria

1. (SC6, E9, N2) For `out=$(nix build .#fluentim)`: the D-Bus harness passes, `scripts/check-nix-output.sh "$out"` passes unchanged, the workspace tests pass offline with the test assets, and `scripts/check-ime-free.sh "$out"` prints `check-ime-free: ok` — zero case-insensitive matches for `mitsume` and `ggml` in `nix-store -qR "$out"`, in `cargo tree -p sweet-fcitx5 -e normal` and in `nm -D` / `nm` of `fluentim.so`; `scripts/check-privacy.sh` (strict) and `scripts/check-provenance.sh` pass; `Cargo.lock` names no `candle`, `onnxruntime`, `llama` or `tract` package.
2. `nix build .#eval` and `nix build .#mitsume-v1-nano` succeed offline from fixed-output pins in `nix/mitsume.nix` (engine commit and model revision as 40-hex strings, one hash per fetched file, no `english.dat`); `crates/fcitx5`, `crates/input`, `crates/rule` and `crates/runtime` gain no Mitsume dependency.
3. `bin/fluentim-mitsume-probe`, run twice with networking disabled, prints byte-identical output that names the pinned engine commit and model revision, lists `avx2` and `fma` among the CPU features, shows non-empty pruned DAGs, and ends with `segments matching a dag edge: <a>/<b>` where `2a >= b`.
4. `crates/eval/tests/mitsume_engine.rs` (needs `FLUENTIM_TEST_MITSUME`) opens the bundle at 1 thread twice and asserts equal `Converted` values (score bits) over a fixed reading set, char-index spans that tile each reading (`segments` contiguous from 0 to the reading's char count), non-empty alternatives whose scores are sorted best first, and DAG edges inside the reading; and asserts `Mitsume::open` refuses `threads == 0` and a directory missing `lexicon.dict`.
5. `nix flake show` lists no `aarch64-linux` output and no `eval-aarch64` package or app; `nix/eval.nix` has no cross-build branch.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f "$mn/model.safetensors" && test -f "$mn/lexicon.dict" && test ! -e "$mn/english.dat" && grep -Eq '[0-9a-f]{40}' nix/mitsume.nix && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test mitsume_engine && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/check-ime-free.sh "$out" | tee /dev/stderr | grep -qx 'check-ime-free: ok' && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! grep -nE '^name = "[^"]*(candle|onnxruntime|llama|tract)' Cargo.lock && ! grep -niE 'mitsume|ggml' crates/fcitx5/Cargo.toml crates/input/Cargo.toml crates/rule/Cargo.toml crates/runtime/Cargo.toml && fs=$(nix flake show 2>&1) && ! grep -qiE 'aarch64' <<<"$fs" && ! grep -qiE 'aarch64|qemu' nix/eval.nix && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-mitsume-probe" > "$t/a" && unshare -rn "$ev/bin/fluentim-mitsume-probe" > "$t/b" && cmp "$t/a" "$t/b" && cat "$t/a" && grep -q 'avx2' "$t/a" && grep -q 'fma' "$t/a" && m=$(grep -E '^segments matching a dag edge: [0-9]+/[0-9]+$' "$t/a" | grep -oE '[0-9]+/[0-9]+') && test $(( 2 * ${m%/*} )) -ge "${m#*/}" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'
```

Heavy: yes

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — coder (build_T001): implemented.
  - Pins (nix/mitsume.nix): engine 2eb502377e1b4fcb04fdd3fa20f801dca2b86772 via fetchgit with submodules, hash sha256-J583I5ILcNW1xN3nMGOXXx8NddazJam09f8FnLY78UM= (from a failing build's "got:"); ggml submodule inside it. Model rev 439969321d08f1a198bb0ce77cb933d98b35bd3f; sha256 from nix-prefetch-url: config.json 4eb058eb…f2ca, vocab.json 14cc2904…7bb7, lexicon.dict d4bc2913…c583 and model.safetensors 1033a602…9a79 (both match the LFS oids). english.dat not fetched. `.#mitsume-v1-nano` = a directory of symlinks to the four fixed-output files.
  - Dependency mechanism: git dep `mitsume-ggml`/`mitsume-core` (same rev) in crates/eval/Cargo.toml only; Cargo.lock adds mitsume-core, mitsume-ggml, rustc-hash 2.1.4, tinyvec 1.13.3, unicode-normalization 0.1.26. Nix: importCargoLock `outputHashes."mitsume-core-0.1.0"` = engine hash (same fetchgit tree) in nix/package.nix and nix/eval.nix; .#eval preBuild links the pinned ggml at $NIX_BUILD_TOP/third_party/ggml (= vendored crate's cpp/../../..), cmake in nativeBuildInputs with dontUseCmakeConfigure. devShell: `.cargo/config.toml` replaces the git source with directory source `target/nix-mitsume/vendor`; the devShell shellHook links target/nix-mitsume to a store dir holding vendor/{mitsume-core,mitsume-ggml}-0.1.0 (copied from .#fluentim's cargoDeps) plus third_party/ggml. No network or ~/.cargo git fetch needed (registry crates as before). scripts/tests/check-privacy-test.sh learns to copy that link into its temp copies (cargo tree/metadata --offline failed there without it: 11/55 → 55/55).
  - Kernels: mitsume-ggml's CMake forces GGML_NATIVE (-march=native, stripped by the Nix wrapper), so .#eval sets NIX_CFLAGS_COMPILE="-mavx -mavx2 -mfma -mf16c"; devShell sets the same plus NIX_ENFORCE_NO_NATIVE=1 so dev tests use the same kernels. cpu_features (ggml_cpu_has_* AND is_x86_feature_detected) = avx+avx2+f16c+fma (no avx512f although this host has it → not native). backend_summary(): `pruner(ggml-cpu(1t)+direct(avx2)) | lm.shared(bidir=false, direct-cpu(avx2-f16c,f16))`. GPU off.
  - Note: upstream `RuntimeOptions::default()` lm_quant is F16 at this commit (brief said Q8_0); Mitsume::open uses the default (only device=Cpu, n_threads set).
  - Probe (.#eval, unshare -rn, twice): byte-identical; engine/model pins printed; DAGs non-empty (e.g. 53 edges on reading 0); `segments matching a dag edge: 75/75`. devShell probe output equals .#eval output after the pin lines. No spike stop rule hit.
  - Flake: systems = [ "x86_64-linux" ]; eval-aarch64 package/app and the cross branch removed; nix flake show has no aarch64.
  - privacy-allowlist.tsv: +1 row `build mitsume-ggml 0.1.0 build.rs exec_cmd 3` (cmake ×2, ninja --version).
  - Verify (dispatch_driver verify): every step passed through check-privacy-test (55/55), incl. workspace tests offline, mitsume_engine (3 tests), check-nix-output, D-Bus harness, check-ime-free ok; it then failed only at strict check-privacy `tree` (the coder-verify worktree holds the patch uncommitted, expected for this mode). The remaining steps run by hand on a committed scratch copy: strict check-privacy all ok, check-provenance ok, lockfile/manifest greps ok, flake show no aarch64, probe 75/75 identical with avx2/fma, `fluentim-eval --compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`.
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): fail, exit 1; output tail:
  ```
  A  nix/mitsume.nix
  M  nix/package.nix
  A  scripts/check-ime-free.sh
  M  scripts/privacy-allowlist.tsv
  M  scripts/tests/check-privacy-test.sh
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
  check-privacy: 失敗
  ```
- 2026-12-15 — orchestrator: attempt 1 rejected at landing Verify (finish, sidecar gsd-path-verify/task-t001-verify, exit 1): every step passed up to `check-privacy.sh`, which failed only `NG tree: git status --porcelain が空ではありません` because a task Verify runs on the uncommitted task patch — the strict tree check cannot pass inside any task Verify. Evidence: .git/gsd-path/dispatch/gsd-path-M006/T001/manual-2026-12-15T132808+0000/verify.json. Rejected diff: 17 paths (/tmp/T001-attempt1.paths), binary patch sha256 a9abf684305e7aefa048823bb3b81cd30ea7731d09bea73f73de10a0a6b0e592, preserved at /home/yuta/.gsd-path/preserve/T001-attempt1.patch.
- 2026-12-15 — orchestrator: plan defect repair (Verify only): `nix develop -c bash scripts/check-privacy.sh` → `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh`, the M005 task-Verify convention (archive 005 T001/T005 Verify); the strict tree check stays in PLAN.md Project verify at ship. T001 does not modify scripts/check-privacy.sh (LESSONS 001 condition not met).
- 2026-12-15 — orchestrator: retry after Verify repair; returned to pending (reconcile: resumable, no retained isolate). The retry re-applies the preserved attempt-1 patch at the new base.
- 2026-12-15 — coder (build_T001, retry 1): re-applied /home/yuta/.gsd-path/preserve/T001-attempt1.patch (`git apply --exclude='.project/*'`, clean at base 5723505; 16 product paths). Reviewed against the contract and landed T002 (T002 touched crates/eval/src/cli.rs, compare.rs, tests/hold_sweep.rs, docs — no overlap; hold_sweep.rs does not use tests/support). No product change beyond attempt 1. Verify (dispatch_driver verify, repaired Verify with CHECK_PRIVACY_SCOPE=generated): pass, exit 0 — workspace tests offline all ok, mitsume_engine 3 passed, check-nix-output ok, D-Bus harness ok, `check-ime-free: ok`, check-privacy-test ok, check-privacy (generated scope) ok, `check-provenance: ok`, flake show no aarch64, probe twice under unshare -rn byte-identical (engine 2eb502377e1b4fcb04fdd3fa20f801dca2b86772, model 439969321d08f1a198bb0ce77cb933d98b35bd3f, cpu features avx+avx2+f16c+fma, `segments matching a dag edge: 75/75`), `compare: identical`. Note: in the primary worktree the devShell hook cannot create target/nix-mitsume until the new untracked files (nix/mitsume.nix, .cargo/) are tracked by git (flake source); the Verify sidecar handles this itself.
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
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
