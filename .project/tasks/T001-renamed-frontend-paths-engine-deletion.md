---
id: T001
title: fcitx5 の設定クレート・静的ライブラリ・C ABI・ヘッダー・型・テストの環境変数を fluentim の名前にし、paths を新しい fluentim-paths に移して sweet-engine と eval の 2 つの tsv を消し、IME・D-Bus ハーネス・評価の出力が M008 と同じことを確かめる
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - crates/paths/Cargo.toml
  - crates/paths/src/lib.rs
  - crates/paths/tests/per_user_paths.rs
  - crates/engine
  - crates/fcitx5
  - crates/fcitx5/cpp/fluentim.h
  - crates/eval
  - crates/input/src/words.rs
  - crates/input/tests/kana.rs
  - crates/log/src/paths.rs
  - crates/log/tests/paths.rs
  - crates/rule/src/lib.rs
  - crates/mitsume/src/ime.rs
  - flake.nix
  - scripts/check-inference-libs.sh
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
  - scripts/privacy-tsv-allowlist.tsv
  - scripts/privacy-allowlist.tsv
  - eval/everyday.tsv
  - eval/newwords.tsv
---

# T001 — fcitx5 の設定クレート・静的ライブラリ・C ABI・ヘッダー・型・テストの環境変数を fluentim の名前にし、paths を新しい fluentim-paths に移して sweet-engine と eval の 2 つの tsv を消し、IME・D-Bus ハーネス・評価の出力が M008 と同じことを確かめる

## Context

M009 removes every sweet-ime name, code path and notice (program SC1); this task is the code half and the milestone's risk burn-down. Owner rulings (INTENT C2, C6, SYNTHESIS § Settled Names): crate `sweet-fcitx5` → `fluentim-fcitx5` (`libsweet_fcitx5.a` → `libfluentim_fcitx5.a`), C ABI prefix `sweet_` → `fluentim_` (25 functions in `crates/fcitx5/src/ffi.rs`, identical set in `crates/fcitx5/cpp/sweet_ime.h`), header `crates/fcitx5/cpp/sweet_ime.h` → `crates/fcitx5/cpp/fluentim.h`, types `SweetContext`/`SweetState`/`SweetCandidateWord`/`SweetNotifyFn` → `Fluentim…`, `Converter::Sweet` → `Converter::Previous` with values 2.7 / 1.39 unchanged (E6), `SWEET_TEST_DBUS_CONFIG` → `FLUENTIM_TEST_DBUS_CONFIG` (E9). Since M008 the IME reaches sweet-engine only through `use sweet_engine::paths` in `crates/fcitx5/src/lib.rs:55` (`data_dir`, `config_file`, `modified`); INTENT C5/C12: create the crate `fluentim-paths` with read-only `config_dir`/`config_file`/`data_dir`/`modified` at exactly M008's paths (pinned by a test), delete the unused romaji-table read/write functions and `zenz_file` (not moved), delete `crates/engine` whole (its `build.rs`, tables, tests). INTENT C10 / DOCS-AUDIT #1, #2 (fix-code): delete `eval/everyday.tsv` and `eval/newwords.tsv`. Behaviour-neutral (ROADMAP M009 Scope out; INTENT N2): `.#eval` built from the renamed crate must reproduce M008's default byte for byte; the M008 project Verify passed on an identical product tree (772fef4), so any difference is this task's.

## Approach

- Renames (task-local shapes, no other task codes against them): Rust `pub struct FluentimContext`; the 25 `#[unsafe(no_mangle)] extern "C" fn fluentim_*` keep their suffixes (`fluentim_init`, `fluentim_context_new`, …, `fluentim_candidate_aux`); header `crates/fcitx5/cpp/fluentim.h` declares exactly that set with enums `FLUENTIM_MOD_{SHIFT,CTRL,ALT}`, `FLUENTIM_RESULT_{CONSUMED,MODE_CHANGED}`, `FLUENTIM_SPAN_{INPUT,CONVERTED,FOCUSED}` (values unchanged) and types `FluentimContext`, `FluentimNotifyFn`; C++ `FluentimEngine`, `FluentimEngineFactory`, `FluentimState`, `FluentimCandidateWord`, log category variable `fluentim_log` (displayed name already `fluentim`), macros `FLUENTIM_DEBUG()`/`FLUENTIM_WARN()`. `crates/fcitx5/CMakeLists.txt`: `cargo build --release --locked -p fluentim-fcitx5` and `${CARGO_TARGET_DIR}/release/libfluentim_fcitx5.a`; CMake project/target names (`fluentim-fcitx5`, `fluentim`, `fluentim_rust`) and the installed `fluentim.so`/`fluentim.conf` stay. A symbol missed on one side must fail the build or the harness load line, never load silently (ROADMAP Risks).
- Settings: in `crates/fcitx5/src/config.rs` rename `SWEET_THRESHOLD_NATS`/`SWEET_STRONG_NATS` and the variant per the Interface contract; keep `REMOVED_KEYS`, the one-warning-per-removed-key behaviour and the literal `converter = sweet` in `crates/fcitx5/tests/config_txt.rs` and `crates/fcitx5/tests/dbus_harness.py` (E8, C7; neither charter pattern matches it). Fix the stale `ffi.rs:19-20` doc comment. `crates/eval` follows the renamed crate (`crates/eval/Cargo.toml` dependency, `cli.rs` `default_thresholds`/`ime_thresholds`/`ime_hold`, tests `ablation.rs`, `cutoff_marginal.rs`, `hold_sweep.rs`, `replay.rs`, `sweep.rs`, …); `default_thresholds` keeps returning 2.7 / 1.39 for every non-`(Mitsume, Ime)` run.
- Evaluation wording (INTENT Scope in: reword code and comments naming the previous scorer "sweet-zenz", behaviour unchanged): `crates/eval/src/compare.rs` `ensure_own` error becomes the contract's text; comments in `compare.rs`, `cli.rs`, `lib.rs`, `slices.rs` and the tests stop naming sweet-engine/sweet-zenz. Tests that fed a `runtime: sweet-zenz` header or `--runtime sweet-zenz` (`against.rs`, `golden.rs`, `mitsume_judge.rs`, `default_check.rs` comments) keep what they prove (any header other than `runtime: own|mitsume` is refused with the one error line; `--runtime` is a usage error) without the literal — e.g. read the committed `eval/baseline/x86_64-xsmall-dev.txt` record, or use another non-own value. No report line or `args:` changes; never edit or re-measure anything under `eval/baseline/` (C3, C9). If `--compare`, the dev sweep or `--default-check` differs, stop with NEEDS-ORCHESTRATOR naming the report and the first differing line.
- `fluentim-paths` (`crates/paths`, package `fluentim-paths`, lib `fluentim_paths`, workspace member): own code written from the XDG Base Directory rule (`$VAR/fluentim` when `$VAR` is absolute, else `$HOME/<default>/fluentim`), not a copy of sweet-engine (program SYNTHESIS "own code, not copied"); no file-write API, env reads only `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`. `crates/fcitx5` depends on it instead of sweet-engine. Do not move `romaji_table_file`, `read_romaji_table`, `load/apply/save/reset_romaji_*`, `zenz_file` (E7, C12); create no new per-user file (N3).
- Path test `crates/paths/tests/per_user_paths.rs` (SC3, E7): one test function (the environment is process-wide) with `fluentim-log` as a dev-dependency, asserting the full resolved paths as in the Interface contract — XDG variables unset and `HOME=<tmp>`: `<tmp>/.config/fluentim/config.txt`, `<tmp>/.local/share/fluentim`, `<tmp>/.local/state/fluentim/log` (`fluentim_log::log_dir`); absolute `XDG_CONFIG_HOME`/`XDG_DATA_HOME`/`XDG_STATE_HOME`: `<x>/fluentim/config.txt`, `<x>/fluentim`, `<x>/fluentim/log`; relative values fall back to `HOME`. Write the suffixes .config/fluentim/config.txt and .local/state/fluentim/log as literal strings in the test. `crates/log/src/paths.rs` behaviour is unchanged (comment only).
- Delete `crates/engine` and its workspace member; drop `fst` and `memmap2` from `[workspace.dependencies]` (`memmap2` stays in `Cargo.lock` through mitsume-core/mitsume-ggml); update `Cargo.lock` offline (`nix develop -c cargo … --offline`), no new or upgraded registry package. The `[profile.dev.package.*]` comment in `Cargo.toml` names the renamed crate.
- Gate scripts (LESSONS 005, ROADMAP Risks): `scripts/privacy-tsv-allowlist.tsv` drops the five `crates/engine/src/*.tsv` rows and the two `eval/*.tsv` rows (its header comment stops naming sweet-ime; reword as upstream data); `scripts/tests/check-privacy-test.sh` fixtures that write into `crates/engine/src/` keep their cases working once the directory is gone (create the directory in the scratch copy or use another fixture path; the `simeji.rs` case must still prove a removed path fails `NG index:`); `scripts/check-privacy.sh` gains the `fluentim-paths` allowance — `crates/paths/src` may read only `env::var(_os)("XDG_CONFIG_HOME"|"XDG_DATA_HOME"|"HOME")` and contains no file-write API (the same API list as the fcitx5/input/rule rule) — with one failing self-test case for each; `scripts/check-privacy.sh` may add `crates/engine/` to its removed paths (a tightening). `scripts/privacy-allowlist.tsv` changes only if the deps resolve changes rows (run `check-privacy.sh` to see). `scripts/check-inference-libs.sh` runs `cargo tree -p fluentim-fcitx5`. `flake.nix`: devShell `FLUENTIM_TEST_DBUS_CONFIG` (and `crates/fcitx5/tests/run-dbus-harness.sh` reads it), flake `description` without the upstream name.
- N4 (judgment, prohibition — Must not: "loosen a privacy or provenance rule while rewriting the gate scripts in the same milestone"; Detail: "The reviewer checks `scripts/check-privacy.sh` and `scripts/check-provenance.sh` diffs only rename paths, add the `fluentim-paths` allowance (env reads of `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`, no file-write API) and drop the sweet-ime-specific checks, with no other rule removed or widened"): in this task the `check-privacy.sh` and `check-privacy-test.sh` diffs do exactly that and nothing else.
- Every remaining SC1 or symbol-pattern hit under this task's files goes (comments in `crates/input`, `crates/log`, `crates/rule`, `crates/fcitx5/src/worker.rs`, `crates/mitsume/src/ime.rs` "the sweet path" wording optional). Do not edit README, docs, LICENSE, `nix/package.nix`, `scripts/check-nix-output.sh`, `scripts/check-provenance.sh` or `.project/research/DOCS-AUDIT.md` (T002 and the orchestrator own them); the installed package keeps the upstream notice file sweet-ime.txt until T002.
- New and renamed files need `git add -N` before `nix build` sees them. Task Verify uses `CHECK_PRIVACY_SCOPE=generated` (LESSONS 006).

## Interface contract

- Settings crate: package `fluentim-fcitx5` in `crates/fcitx5`, Rust lib `fluentim_fcitx5`, static library `libfluentim_fcitx5.a`, header `crates/fcitx5/cpp/fluentim.h`, C ABI prefix `fluentim_`; re-exported at the crate root as before: `fluentim_fcitx5::{Settings, Converter, converter_thresholds, MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, PREVIOUS_STRONG_NATS}`; `pub enum Converter { Previous, Mitsume }` with `Converter::Previous.key() == "previous"`; `pub const PREVIOUS_THRESHOLD_NATS: f64 = 2.7;`, `pub const PREVIOUS_STRONG_NATS: f64 = 1.39;`; MITSUME values unchanged (1.0 / 3.0).
- Test environment variable: `FLUENTIM_TEST_DBUS_CONFIG`, set by the `flake.nix` devShell and read by `crates/fcitx5/tests/run-dbus-harness.sh`; the previous variable is read nowhere.
- Paths crate: package `fluentim-paths` in `crates/paths`, lib `fluentim_paths`, `pub fn config_dir() -> Option<PathBuf>`, `pub fn config_file() -> Option<PathBuf>`, `pub fn data_dir() -> Option<PathBuf>`, `pub fn modified(path: Option<PathBuf>) -> Option<std::time::SystemTime>`; `config.txt` at `$XDG_CONFIG_HOME/fluentim/config.txt` (default ~/.config/fluentim/config.txt), data at `$XDG_DATA_HOME/fluentim` (default ~/.local/share/fluentim), input log at `$XDG_STATE_HOME/fluentim/log` (default ~/.local/state/fluentim/log), pinned by `crates/paths/tests/per_user_paths.rs`.
- Evaluation refusal line for a report without `runtime: own|mitsume`: `the report was recorded with the deleted upstream zenz scorer and cannot be rerun; the zenz path was removed in M008 and the report is a read-only record` (stderr, `fluentim-eval: error:` prefix, exit 1).
- Deleted paths: `crates/engine`, `eval/everyday.tsv`, `eval/newwords.tsv`; workspace members `crates/{fcitx5,rule,input,log,eval,mitsume,paths}`.

## Intent coverage

- SC2
- SC3
- SC5

## Acceptance criteria

1. (C2, C6) The renames of the Interface contract and Approach are complete: `crates/fcitx5/Cargo.toml` names `fluentim-fcitx5`; CMake builds and links `libfluentim_fcitx5.a`; `crates/fcitx5/cpp/sweet_ime.h` is gone and `crates/fcitx5/cpp/fluentim.h` declares exactly the 25 `fluentim_*` functions `ffi.rs` exports; both charter patterns (`sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_` case-insensitive, `\bSweet[A-Z]|Converter::Sweet|SWEET` case-sensitive) find nothing in `crates`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `scripts/check-inference-libs.sh`, `scripts/check-privacy.sh`, `scripts/tests/check-privacy-test.sh`, `scripts/privacy-tsv-allowlist.tsv`, `scripts/privacy-allowlist.tsv`.
2. (C5, C12, E7) `crates/paths` (`fluentim-paths`) provides the four read-only functions; `crates/fcitx5` depends on it and not on sweet-engine; `crates/engine` does not exist; the romaji-table functions and `zenz_file` exist nowhere; `fst`/`memmap2` are gone from `[workspace.dependencies]`; `Cargo.lock` has no package named with `sweet`.
3. (SC3, E8, E9, N3) `.#fluentim` builds; the D-Bus harness run through the devShell (with `FLUENTIM_TEST_DBUS_CONFIG` set) exits 0 with its load-line check and the removed-keys scene (`converter = sweet`) passing; `crates/paths/tests/per_user_paths.rs` pins the exact M008 paths of `config.txt`, the data dir and the input log under unset, absolute and relative `XDG_*` and passes in `cargo test --workspace --locked`.
4. (N4, LESSONS 005) `scripts/check-privacy.sh` enforces the `fluentim-paths` allowance (env reads only `XDG_CONFIG_HOME`/`XDG_DATA_HOME`/`HOME`, no file-write API in `crates/paths/src`) with a failing self-test case each; `scripts/tests/check-privacy-test.sh` passes with no fixture writing into a missing `crates/engine/src/`; no other privacy rule is removed or widened; `scripts/privacy-tsv-allowlist.tsv` has no row for a deleted file; `CHECK_PRIVACY_SCOPE=generated` `check-privacy.sh` passes.
5. (SC2, E5, E6, N2) `.#eval` built at this task's tree: `--default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` output equals `eval/baseline/m008-default-check.txt` and ends `verdict: pass`; `unshare -rn … --compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical`; the dev sweep command from the first line of `eval/baseline/m008-mitsume-dev-sweep.txt` reproduces that file byte for byte; `eval/baseline/` is byte-identical to 40de134; `PREVIOUS_THRESHOLD_NATS`/`PREVIOUS_STRONG_NATS` are 2.7 / 1.39; the refusal line is the contract's text and its tests pass.
6. (SC5, N5) `.#fluentim` and `.#eval` build for x86_64-linux with CPU only; `scripts/check-inference-libs.sh` (now `cargo tree -p fluentim-fcitx5`) prints ok on the installed package; `scripts/check-nix-output.sh` still prints ok (package layout unchanged by the rename).
7. (C10, DOCS-AUDIT #1, #2) `eval/everyday.tsv` and `eval/newwords.tsv` do not exist and nothing reads or allowlists them.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG" && test -z "${SWEET_TEST_DBUS_CONFIG:-}"' && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && grep -q 'crates/paths' scripts/tests/check-privacy-test.sh && grep -q 'crates/paths' scripts/check-privacy.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && ! test -e crates/engine && ! test -e eval/everyday.tsv && ! test -e eval/newwords.tsv && ! test -e crates/fcitx5/cpp/sweet_ime.h && grep -q '^name = "fluentim-paths"' crates/paths/Cargo.toml && grep -q '^name = "fluentim-fcitx5"' crates/fcitx5/Cargo.toml && grep -qF 'libfluentim_fcitx5.a' crates/fcitx5/CMakeLists.txt && test "$(grep -c -E 'extern "C" fn fluentim_' crates/fcitx5/src/ffi.rs)" -eq 25 && diff <(grep -o -E 'fn fluentim_[a-z_]+' crates/fcitx5/src/ffi.rs | sed 's/fn //' | sort -u) <(grep -o -E '\bfluentim_[a-z_]+\(' crates/fcitx5/cpp/fluentim.h | tr -d '(' | sort -u) && grep -qE '\.config/fluentim/config\.txt' crates/paths/tests/per_user_paths.rs && grep -qE '\.local/state/fluentim/log' crates/paths/tests/per_user_paths.rs && grep -qF 'pub const PREVIOUS_THRESHOLD_NATS: f64 = 2.7;' crates/fcitx5/src/config.rs && grep -qF 'pub const PREVIOUS_STRONG_NATS: f64 = 1.39;' crates/fcitx5/src/config.rs && ! git grep -n -E 'romaji_table_file|zenz_file|save_romaji_rules' -- crates && ! git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- crates Cargo.toml Cargo.lock flake.nix scripts/check-inference-libs.sh scripts/check-privacy.sh scripts/tests/check-privacy-test.sh scripts/privacy-tsv-allowlist.tsv scripts/privacy-allowlist.tsv && ! git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET' -- crates Cargo.toml Cargo.lock flake.nix scripts/check-inference-libs.sh scripts/check-privacy.sh scripts/tests/check-privacy-test.sh scripts/privacy-tsv-allowlist.tsv scripts/privacy-allowlist.tsv && git diff --quiet 40de134 -- eval/baseline && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && grep -qx 'verdict: pass' "$t/d.txt" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$a" && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt
```

Heavy: yes

## Log

- 2026-12-17 — created by planner
