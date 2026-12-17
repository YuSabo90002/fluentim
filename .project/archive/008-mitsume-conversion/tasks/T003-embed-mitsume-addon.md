---
id: T003
title: 固定版の Mitsume（ggml を含む）を fcitx5 addon に静的にリンクして converter = mitsume で選べるようにし、束・english.dat・使用許諾の表示を入れ、check-ime-free を推論ライブラリの検査に置き換える
wave: 1
deps: [T001, T002]
status: done
agent: build_T003
base: 5e3c042e42422a58509da37b895564985549a42d
worktree: null
task_branch: null
files:
  - Cargo.lock
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/CMakeLists.txt
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
  - crates/eval/Cargo.toml
  - nix/package.nix
  - nix/eval.nix
  - nix/mitsume.nix
  - flake.nix
  - scripts/check-ime-free.sh
  - scripts/check-inference-libs.sh
  - scripts/check-nix-output.sh
  - scripts/check-provenance.sh
  - scripts/privacy-allowlist.tsv
  - README.md
---

# T003 — 固定版の Mitsume（ggml を含む）を fcitx5 addon に静的にリンクして converter = mitsume で選べるようにし、束・english.dat・使用許諾の表示を入れ、check-ime-free を推論ライブラリの検査に置き換える

## Context

CHARTER correction 2026-12-16 / INTENT C1 ("そのまま組み込む"): the pinned mitsume-engine (mitsume-core, mitsume-ggml and its ggml) may be built into and run by the IME's installed run-time path; every other external inference library and GPU stay vetoed. This task is wave-1 blocker (a) — `.#fluentim` builds `sweet-fcitx5` with `mitsume-ggml` statically linked, `fluentim.so` loads in fcitx5 (D-Bus harness) and `nm` shows ggml from the pinned build only — and the walking skeleton: `converter = mitsume` in the installed addon converts through `fluentim-mitsume` (log line names the bundle path and thread count), with Mitsume's notices installed and the E10 check passing, while the default stays `sweet` (SYNTHESIS § For the planner). SC7 / E10: search space `Cargo.lock` and the `.#fluentim` closure; no `candle`/`onnxruntime`/`llama`/`tract` package, ggml present only as built by mitsume-ggml at the pinned revision. SYNTHESIS § Nix build of ggml (factor the eval's Mitsume build setup into `nix/mitsume.nix`, pinned ggml at `$NIX_BUILD_TOP/third_party/ggml`, `cmake`, `NIX_CFLAGS_COMPILE = "-mavx -mavx2 -mfma -mf16c"`, static `ggml`/`ggml-base`/`ggml-cpu`/bridge, OpenMP/CUDA/Vulkan/Metal off), § Licence notices timing (the first task that installs Mitsume installs its notices), § Converter selection (settings key `converter = sweet|mitsume`, switch through `JudgeWorker::replace`, loader opens only — no warm-up conversion — at `ime_threads()`, at most one judge converts at any time; when the converter is `mitsume` and `threshold_nats` is not set by the user, the Mitsume default threshold applies). Read INTENT.md (SC7, E6, E10, N2, N9), evidence-codebase.md (§ Mitsume is pinned three ways, § Installed licence notices), and `crates/fcitx5/src/{lib,worker,config}.rs`.

## Approach

- Rust: `sweet-fcitx5` depends on `fluentim-mitsume`. In `crates/fcitx5/src/lib.rs` add the Mitsume bundle lookup (first existing of: `FLUENTIM_MITSUME` env, `FLUENTIM_DATADIR/mitsume-v1-nano`, `paths::data_dir()/mitsume-v1-nano`, each `XDG_DATA_DIRS` entry's `fluentim/mitsume-v1-nano`) and a loader that opens `fluentim_mitsume::Mitsume` at `fluentim_mitsume::ime_threads()` and wraps it in `fluentim_mitsume::judge::MitsumeJudge` (T005 replaces this with the IME-grade judge). No conversion in the loader. It prints exactly `fluentim: mitsume-v1-nano loaded from <dir> (threads: <n>; english.dat: yes|no)` or `fluentim: mitsume-v1-nano not found`. Converter switches go through `JudgeWorker::replace` with distinct keys (`mitsume`, and the zenz model keys for `sweet`); a `zenz_model` change while the converter is `mitsume` loads nothing. Keep the zenz path unchanged for `converter = sweet` (the default).
- Settings (`crates/fcitx5/src/config.rs`): key `converter` with values `sweet` (default) and `mitsume`, placed in `KEYS` right before `zenz_model`; an invalid value warns and keeps the default (existing rule); `pub const MITSUME_THRESHOLD_NATS: f64 = 2.0;` (M006 dev choice, provisional until T008's sweep); when the converter is `mitsume` and `threshold_nats` is not set in `config.txt`, the threshold in effect (and in the summary line) is `MITSUME_THRESHOLD_NATS`. Update `crates/fcitx5/tests/config_txt.rs` for the new key, the summary order and the threshold rule.
- E6 test in `crates/fcitx5/tests/worker.rs`: a mock judge records entry/exit of every `judge` call; across a `replace` from one mock to another, no two calls overlap in time and every result after the swap comes from the new judge. Do not weaken existing worker tests.
- Nix: factor the eval's Mitsume build setup (third_party/ggml link, `cmake`, the CFLAGS) into `nix/mitsume.nix` and use it from `nix/package.nix` and `nix/eval.nix` (the eval's behaviour unchanged). `nix/package.nix` builds the addon with mitsume-ggml statically linked (the addon's CMake build calls `cargo build -p sweet-fcitx5`; link whatever ggml's static libs need: `stdc++`, `m`, `pthread`; no OpenMP; keep `--exclude-libs,ALL`), installs the bundle's four files (from `mitsume.bundle`, unmodified) and `english.dat` from `.#mitsume-english-dat` (T002) under `share/fluentim/mitsume-v1-nano/`, and the notices: `$out/share/fluentim/licenses/mitsume-engine.txt` (= `${engineSrc}/LICENSE`, Apache-2.0), `$out/share/fluentim/licenses/mitsume-v1-nano.txt` (fluentim-written: repository `sizumita/mitsume-v1-nano`, revision, Apache-2.0, files installed unmodified, `english.dat` built from SCOWL with one fixed count and not used by the IME, INTENT C9), `$out/share/fluentim/licenses/mitsume-single-kanji.txt` (= `${engineSrc}/crates/mitsume-core/data/single_kanji.LICENSE`, Mozc BSD-3-Clause), `$out/share/fluentim/licenses/mitsume-signs.txt` (= `…/signs.LICENSE`, Unicode License v3), `$out/share/fluentim/licenses/ggml.txt` (= `${engineSrc}/third_party/ggml/LICENSE`, MIT). The postFixup RPATH handling must keep fcitx5's closure out; the AVX2/FMA/F16C requirement this adds is stated in README. Rewrite the now-false comments ("Nothing here may reach .#fluentim", "check-ime-free", the Cargo.toml comment in `crates/eval/Cargo.toml` "never in the IME") to the 2026-12-16 correction; `CMakeLists.txt`'s `FLUENTIM_DATADIR` description and `crates/fcitx5/cpp/engine.cpp`'s warning name the bundle as well.
- Checks: delete `scripts/check-ime-free.sh`; add `scripts/check-inference-libs.sh <out>` (E10): fails with `check-inference-libs: NG …` lines and exit 1 when `Cargo.lock` has a package named like `candle`, `onnxruntime`/`ort`, `llama`, `tract`; when the closure (`nix-store -qR <out>`) has a store path naming any of those or a `ggml` path; when `cargo tree -p sweet-fcitx5 -e normal --locked --offline` shows `mitsume-ggml` from any source other than the pinned git rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`; when `nm` of `$out/lib/fcitx5/fluentim.so` shows no ggml symbol (it must be statically linked) or shows `llama_`/`onnx`/`tract`/`candle` symbols; a tool failure is a failure; prints `check-inference-libs: ok` otherwise; header comment states the search space exactly as E10. `scripts/check-nix-output.sh`: require the bundle's five files (the four with their pinned SHA-256 from `nix/mitsume.nix`'s `modelHashes`) and the five new notices (Apache-2.0, BSD-3-Clause/Mozc, Unicode, MIT text present); keep the existing zenz/system.dict requirements (they leave in T012). `scripts/check-provenance.sh`: also require README to name Mitsume, `Apache-2.0`, `ggml`, `MIT`, `Unicode`. `scripts/privacy-allowlist.tsv`: rewrite only the reason of the `mitsume-ggml` row (it is now built into the addon by the 2026-12-16 correction; checked by `scripts/check-inference-libs.sh`), the six matched columns unchanged.
- D-Bus harness: `crates/fcitx5/tests/run-dbus-harness.sh` also unsets `FLUENTIM_MITSUME`; `crates/fcitx5/tests/dbus_harness.py` updates `DEFAULT_LINE` for `converter = sweet` and adds a config scene: write `converter = mitsume`, type `kyouha` and a sentence, see exactly one load line `fluentim: mitsume-v1-nano loaded from <PKG>/share/fluentim/mitsume-v1-nano (threads: …; english.dat: yes)`, a non-empty preedit, and Enter committing text without romaji; then back to `converter = sweet`. Every other check unchanged.
- README: the converter setting, the installed bundle and notices, the CPU requirement, the 2026-12-16 correction (Mitsume embedded); keep the zenz text (removed in T012).
- N2 (judgment; the reviewer checks it). Must not: "learn from the user's typing (Mitsume input history, user lexicon, any learning feature)". Detail: "Charter veto on learning and user dictionaries: the reviewer checks the IME configures Mitsume with history and user features unfed and that nothing typed is persisted for conversion". So the addon never calls `record_input`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `convert_live` or any commit API, and writes no file for conversion.
- If the ggml static link cannot be made to work inside the fcitx5 CMake build without a dynamic ggml or `GGML_NATIVE` off, stop with NEEDS-ORCHESTRATOR (SYNTHESIS runner-up lost on measured kernels; an owner ruling is needed).

## Interface contract

- Installed bundle: `$out/share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` — the four pinned files unmodified and `english.dat` byte-identical to `$(nix build .#mitsume-english-dat --print-out-paths)/english.dat`. Tests read it through `FLUENTIM_TEST_MITSUME_IME`; `FLUENTIM_TEST_MITSUME` stays the bundle without `english.dat` (`.#mitsume-v1-nano`).
- Installed notices: `$out/share/fluentim/licenses/{mitsume-engine.txt,mitsume-v1-nano.txt,mitsume-single-kanji.txt,mitsume-signs.txt,ggml.txt}` (plus the existing ones).
- Settings: `config.txt` key `converter` = `sweet` | `mitsume` (default `sweet` until T010), in `KEYS` immediately before `zenz_model`; `pub enum Converter { Sweet, Mitsume }` with `key()` returning `"sweet"`/`"mitsume"`, field `Settings.converter`, and `pub const MITSUME_THRESHOLD_NATS: f64` in `sweet_fcitx5::config`, both re-exported at the crate root; with `converter = mitsume` and no `threshold_nats` line, the rule's `threshold_nats` is `MITSUME_THRESHOLD_NATS`.
- Log lines: `fluentim: mitsume-v1-nano loaded from <dir> (threads: <n>; english.dat: yes|no)`; `fluentim: mitsume-v1-nano not found`.
- E10 check: `scripts/check-inference-libs.sh <out of nix build .#fluentim>`, run in the devShell, prints `check-inference-libs: ok` and exits 0, else `NG` lines and exit 1 (usage error exit 2).
- Fixed in `crates/fcitx5/src/lib.rs` for T005 to replace: the private function that builds the Mitsume judge from the bundle dir and `ime_threads()`.
- `nix/mitsume.nix` exports `englishCount` (an integer, the fixed uniform count of the installed `english.dat`) and `englishDat` (a derivation whose output holds exactly `english.dat`); flake package `mitsume-english-dat` (= `englishDat`, `$out/english.dat`). The documented rebuild command is `nix build .#mitsume-english-dat --rebuild`.

## Intent coverage

- SC7

## Acceptance criteria

1. (SC7, E10, N9) `scripts/check-inference-libs.sh "$out"` passes on `.#fluentim`: no `candle`/`onnxruntime`/`llama`/`tract` in `Cargo.lock` or the closure, ggml statically linked into `fluentim.so` and only from mitsume-ggml at rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`; `scripts/check-ime-free.sh` is gone.
2. (blocker a, walking skeleton) `.#fluentim` builds with Mitsume embedded; the D-Bus harness passes, including the new `converter = mitsume` scene whose load line names the installed bundle; the default converter stays `sweet` and every other harness check is unchanged.
3. The bundle, `english.dat` (byte-identical to `.#mitsume-english-dat`) and the five Mitsume/ggml notices are installed; `scripts/check-nix-output.sh`, `scripts/check-provenance.sh` and `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` pass.
4. (E6) `crates/fcitx5/tests/worker.rs` proves no overlap of `judge` calls across a replace; `crates/fcitx5/tests/config_txt.rs` covers `converter` and the Mitsume default threshold rule.
5. The eval's `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` stay `compare: identical`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && ! test -e scripts/check-ime-free.sh && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && cmp "$out/share/fluentim/mitsume-v1-nano/english.dat" "$(nix build .#mitsume-english-dat --no-link --print-out-paths)/english.dat" && for f in mitsume-engine.txt mitsume-v1-nano.txt mitsume-single-kanji.txt mitsume-signs.txt ggml.txt; do test -s "$out/share/fluentim/licenses/$f" || exit 1; done && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-fcitx5 && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && bash scripts/check-provenance.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical'
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): consumed T002 contract updated (no per-count packages); `mitsume-v1-nano.txt` notice says `english.dat` is not used by the IME.
- 2026-12-16 — build_T003 (coder): implemented. sweet-fcitx5 depends on fluentim-mitsume (Cargo.lock +1 line); mitsume-ggml's build.rs builds ggml/ggml-base/ggml-cpu/bridge static inside the addon's CMake→cargo build with no engine patch, no dynamic ggml and GGML_NATIVE as pinned (CFLAGS `-mavx -mavx2 -mfma -mf16c`, factored into `nix/mitsume.nix` `ggmlBuild` and used by package.nix, eval.nix and the devShell); CMake links `stdc++ m` and keeps `--exclude-libs,ALL`; closure unchanged apart from gcc libs (no fcitx5, no ggml path). lib.rs: `mitsume_paths`, private `mitsume_judge(dir)` (opens at `ime_threads()`, no conversion; for T005), `load_mitsume` (the two log lines), `select_converter`; config.rs: `Converter`, `converter` key before `zenz_model`, `MITSUME_THRESHOLD_NATS = 2.0` applied when converter = mitsume and no valid threshold line (invalid-value warnings name the default in effect). Bundle + english.dat + five notices installed; check-ime-free.sh deleted, check-inference-libs.sh added; check-nix-output/provenance, privacy allowlist reason, README, harness (new converter scene) updated. N2: the addon calls only MitsumeJudge (public `convert`), writes nothing for conversion.
- 2026-12-16 — build_T003 (coder): Verify via `dispatch_driver.py verify --task-id T003`: pass (exit 0; check-nix-output ok, check-inference-libs ok, cargo tests ok, D-Bus harness ALL PASSED incl. `mitsume-v1-nano loaded from <PKG>/share/fluentim/mitsume-v1-nano (threads: 8; english.dat: yes)`, provenance ok, privacy ok, both eval compares identical). New untracked file needing `git add -N`: scripts/check-inference-libs.sh; deleted: scripts/check-ime-free.sh.
- 2026-12-16 — orchestrator: ran `git add -N scripts/check-inference-libs.sh` so the Nix flake sees the new file (intent-to-add only).
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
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
