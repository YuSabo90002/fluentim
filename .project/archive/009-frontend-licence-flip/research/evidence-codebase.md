# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-17 (HEAD 40de13406a9d282a6f954d3af846cf8882450ea2, main after M008 integrate; inspected in the verify sidecar)
Checks run (static only, per owner cost constraint "測り直しは最小限で"; no build, test suite, D-Bus harness or evaluation was run):
- `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` (charter SC1, verbatim from `.project/CHARTER.md:41`) → 340 lines in 62 files (breakdown in findings).
- `git grep -n -i sweet` with the same exclusions → 421 lines (81 more than SC1; the extra lines are listed in a finding).
- `git grep -n 'sweet_engine' -- crates`, `git grep -n -E 'crates/engine|\.\./engine|engine/src'` → dependency map of `crates/engine`.
- `diff` of `fn sweet_*` exports in `crates/fcitx5/src/ffi.rs` vs `crates/fcitx5/cpp/sweet_ime.h` → identical set of 25 functions.
- `git diff --stat 772fef4 40de134 -- . ':!.project'` → empty (product tree at HEAD equals the M008 build-complete commit).
- Build/test status is cited, not re-measured: `.project/archive/008-mitsume-conversion/build/verify-ledger.jsonl` last entry (14th line), `commit 772fef448f9f…`, `result pass`, `exit_code 0`, recorded 2026-12-17T09:35:29Z; its command runs `nix build .#fluentim` + `check-nix-output.sh` + `check-inference-libs.sh` + english.dat rebuild + `cargo test --workspace --locked` + `run-dbus-harness.sh` + `check-privacy-test.sh` + further checks.

## Map

- **Stack**: Rust workspace (edition 2024, resolver 3, `Cargo.toml`) of 7 crates: `crates/engine` (package `sweet-engine`), `crates/fcitx5` (package `sweet-fcitx5`, `crate-type = ["staticlib","rlib"]`), `crates/rule` (`fluentim-rule`), `crates/input` (`fluentim-input`), `crates/log` (`fluentim-log`), `crates/eval` (`fluentim-eval`, lib + bins `fluentim-eval`, `fluentim-mitsume-probe`), `crates/mitsume` (`fluentim-mitsume`). Pinned git deps `mitsume-core`/`mitsume-ggml` at `2eb50237…` (replaced by a Nix-store vendor dir via `.cargo/config.toml`). C++20 fcitx5 addon (`crates/fcitx5/cpp/engine.cpp`, 391 lines, CMake ≥3.16, `Fcitx5Core 5.0.0`). Nix flake, nixpkgs pinned `0dc498bf…`, x86_64-linux only; packages `fluentim` (= default), `eval`, `eval-data`, `mitsume-v1-nano`, `mitsume-english-dat`; app `eval`; `overlays.default`; one devShell. Bash gate scripts under `scripts/`; Python D-Bus harness `crates/fcitx5/tests/dbus_harness.py`.
- **Entry points**: fcitx5 loads `lib/fcitx5/fluentim.so` (CMake target `fluentim`, links `${CARGO_TARGET_DIR}/release/libsweet_fcitx5.a` built by `cargo build --release --locked -p sweet-fcitx5`, `crates/fcitx5/CMakeLists.txt:21,27`). C ABI: 25 `#[unsafe(no_mangle)] extern "C" fn sweet_*` in `crates/fcitx5/src/ffi.rs`, declared in `crates/fcitx5/cpp/sweet_ime.h`. Evaluation: `nix run .#eval` → `fluentim-eval` (`crates/eval/src/main.rs`).
- **Architecture**: C++ addon forwards key events to the Rust `SweetContext` (per input context) through the C ABI; `fluentim-input` is the implicit-commit state machine and romaji composer; `fluentim-rule` holds the judge seam and rule logic; `fluentim-mitsume` wraps the pinned Mitsume engine (the only converter since M008 T012) and its judge; a worker thread runs judgments and notifies the C++ side, which calls `sweet_apply_live` on its main thread. `fluentim-log` writes the opt-in input log under `$XDG_STATE_HOME`. `fluentim-eval` replays corpora through the same input machine/judge and depends on `sweet-fcitx5` for the IME's default settings and thresholds.
- **Conventions**: crates named `fluentim-*`, lib names `fluentim_*`; doc comments heavy, citing milestone/task ids (`M008 T012`) and charter corrections; integration tests in `crates/*/tests/*.rs` with `support/mod.rs`; user docs and gate scripts in Japanese, code comments in English; commit subjects `T0NN: <日本語の要約>` for tasks and `build:`/`plan:`/`ship:`/`integrate:` for pipeline commits; checks fail with one `bad`/`NG` line per failure. Gate scripts pin exact names/paths (allowlists must name every tracked `.tsv`; stale rows fail).
- **Maturity**: all crates build and test green at 772fef4 per the ledger (cited above). `#[test]` counts: engine 36, eval 117, fcitx5 66, input 165, log 17, mitsume 25, rule 41. D-Bus harness drives a real fcitx5. `crates/engine` is ~7.3k Rust lines + 5 TSV tables of which the IME uses only 3 functions of `paths` (see findings) — the rest is dead code kept for its own tests.
- **Recent activity**: last 25 commits are M008 (Mitsume as default converter: T009–T013, wave reviews, ship 2e084bd, integrate 40de134). Since 2026-12-01 non-`.project` churn clusters in `crates/eval` (179 file-touches), `crates/input` (70), `crates/fcitx5` (64), `crates/rule` (49), `eval/baseline` (48), deleted `crates/runtime` (28) and `crates/zenz` (14), `crates/mitsume` (12).

## Finding: The only production use of sweet-engine is three `paths` functions in the fcitx5 crate

- **Claim**: Outside `crates/engine` itself, `sweet_engine` is referenced only by `crates/fcitx5/src/lib.rs:55` (`use sweet_engine::paths;`), which calls `paths::data_dir()` (`:102`, Mitsume bundle lookup), `paths::config_file()` and `paths::modified()` (`:238`, `:335-336`, config.txt reload stamp). No other crate depends on `sweet-engine` (`Cargo.lock:225-243`: only `sweet-fcitx5` lists it). `fluentim-eval`, `fluentim-input`, `fluentim-rule`, `fluentim-log`, `fluentim-mitsume` do not.
- **Source**: `git grep -n 'sweet_engine' -- crates`; `crates/fcitx5/Cargo.toml:12`; `Cargo.lock:31,225-243`.
- **Confidence**: high
- **Why it matters here**: Deleting `crates/engine` needs only those three functions (≈20 lines: `xdg_dir`, `config_dir`, `data_dir`, `config_file`, `modified`) to move; the rest of `paths.rs` (`zenz_file`, `romaji_table_file`, `read/load/apply/save/reset_romaji_*`) has no caller in the IME and is used only by `crates/engine/tests/romaji_table.rs`. The user romaji table (`~/.config/fluentim/romaji.tsv`) is already unreachable from the IME — deleting it is behaviour-neutral, but it is a feature loss a define session may want stated.

## Finding: Moving `paths` into `fluentim-log` or into the fcitx5/input/rule source dirs trips check-privacy as written

- **Claim**: `scripts/check-privacy.sh` (b) allows env reads in `crates/log/src` only as `env::var(_os)("XDG_STATE_HOME"|"HOME")` in `crates/log/src/paths.rs` (`:51-53`, `:378-407`); `config_dir`/`data_dir` read `XDG_CONFIG_HOME`/`XDG_DATA_HOME`, so putting them in fluentim-log fails (b). `crates/fcitx5/src`, `crates/fcitx5/cpp`, `crates/input/src`, `crates/rule/src` must contain no file-write API (`fs::write`, `fs::rename`, `fs::create_dir_all`, `fs::remove_file`, …) (`:31-37`), so moving `save_romaji_rules`/`reset_romaji_rules` there fails the code check. The read-only trio (`config_file`, `data_dir`, `modified`) has no write API and can live in the fcitx5 crate or a new crate.
- **Source**: `scripts/check-privacy.sh:31-53,369,378-412`; `crates/engine/src/paths.rs:11-39,98-129`; `crates/log/src/paths.rs:6-15` (already duplicates the `xdg_dir` rule for state, comment names "sweet-engine's paths.rs").
- **Confidence**: high
- **Why it matters here**: The roadmap says "move `paths` into a fluentim crate" without naming it; the destination choice decides whether check-privacy must be edited too.

## Finding: Charter SC1 grep prints 340 lines in 62 files at HEAD; only 3–4 are in README's `### sweet-ime` section

- **Claim**: Hits by area: `crates/fcitx5/cpp` 86 (engine.cpp 52, sweet_ime.h 34); docs 60 (evaluation.md 42, walkthrough.md 12, m008-mitsume.md 6); `crates/fcitx5/src` 43 (ffi.rs 30, config.rs 7, lib.rs 5, worker.rs 1); `crates/fcitx5` tests+build 34 (config_txt.rs 18, log_recorder 4, log_gate 3, worker 2, run-dbus-harness.sh 2, keysym 1, Cargo.toml 2, CMakeLists.txt 2); `crates/eval` tests+manifest 26; `crates/engine` 24 (deleted with the crate); `crates/eval/src` 19 (cli.rs 12, compare.rs 5, lib.rs 1, slices.rs 1); scripts 17 (check-nix-output 6, check-provenance 4, check-inference-libs 4, privacy-tsv-allowlist 3); README.md 9; eval data+baselines 7; `crates/input|log|rule` comments 5; Cargo.toml+lock 5; nix+flake 4; LICENSE 1. README lines: 7 (intro), 13, 27, 32, 46, 48 (body) and 171, 173, 175 (`### sweet-ime` under `## 出典とライセンス`). README has no heading named "history".
- **Source**: SC1 command above, output grouped with awk; `grep -n '^#' README.md`.
- **Confidence**: high
- **Why it matters here**: SC1 permits only "lines in README.md's history section"; which README section that is, and whether line 7's intro may stay, must be ruled. Everything else (≈330 lines) must be renamed, reworded or deleted.

## Finding: Every remaining sweet-ime identifier, by kind

- **Claim**:
  - Crates/packages: `sweet-engine` (`crates/engine/Cargo.toml:2`), `sweet-fcitx5` (`crates/fcitx5/Cargo.toml:2`) → Rust paths `sweet_engine::`, `sweet_fcitx5::` (eval src/tests, fcitx5 tests), `Cargo.lock:31,225,234,242`, `Cargo.toml:16` comment, `crates/eval/Cargo.toml:25,29`.
  - Static library / CMake: `libsweet_fcitx5.a`, `cargo build … -p sweet-fcitx5` (`crates/fcitx5/CMakeLists.txt:21,27`). CMake project/target are already `fluentim-fcitx5`/`fluentim`/`fluentim_rust`.
  - C ABI (header `crates/fcitx5/cpp/sweet_ime.h`, `#include "sweet_ime.h"` at engine.cpp:38): 25 functions `sweet_init, sweet_context_new/free/set_notify/set_info, sweet_process_key, sweet_apply_live, sweet_select_candidate, sweet_commit_all, sweet_commit_text, sweet_reset, sweet_focus_out, sweet_click, sweet_is_open, sweet_set_open, sweet_is_active, sweet_set_left_context, sweet_preedit_text/caret/span/span_count, sweet_candidate/_aux/_count/_cursor`; enums `SWEET_MOD_{SHIFT,CTRL,ALT}`, `SWEET_RESULT_{CONSUMED,MODE_CHANGED}`, `SWEET_SPAN_{INPUT,CONVERTED,FOCUSED}`; types `SweetContext`, `SweetNotifyFn`. Rust and header export sets are identical (diff empty).
  - C++ internals: `class SweetEngine`, `SweetState`, `SweetCandidateWord`, log category `sweet_log` (displayed name already "fluentim"), macros `SWEET_DEBUG()`, `SWEET_WARN()` (engine.cpp:42-46,78-101,249).
  - Rust symbols: `struct SweetContext` (`crates/fcitx5/src/lib.rs:189`), consts `SWEET_THRESHOLD_NATS = 2.7`, `SWEET_STRONG_NATS = 1.39` (`config.rs:60,64`), enum variant `Converter::Sweet` with key `"sweet"` (`config.rs:74,85,377`).
  - Env var: `SWEET_TEST_DBUS_CONFIG` (`flake.nix:104`, `crates/fcitx5/tests/run-dbus-harness.sh:91-92`). No other `SWEET_*` env var exists.
  - Nix: flake `description` "derived from Sweet IME" (`flake.nix:2`), `meta.description` (`nix/package.nix:155`), installed `share/fluentim/licenses/sweet-ime.txt` from `../LICENSE` (`nix/package.nix:129`). Nix attribute names are already `fluentim`/`eval`/… (no sweet attr).
  - Scripts: `check-nix-output.sh` requires and exempts `licenses/sweet-ime.txt` (`:7,47,79-82`); `check-provenance.sh` requires the sweet-ime root import commit `e9c02cab…`, LICENSE line "Copyright (c) 2026 Sweet IME contributors" and README word `sweet-ime` (`:5-60`); `check-inference-libs.sh` runs `cargo tree -p sweet-fcitx5` (`:21,90,94,105`); `privacy-tsv-allowlist.tsv` names 5 `crates/engine/src/*.tsv` and describes eval TSVs as read by `sweet-cli` (`:4-11`).
  - Notices/licence: `LICENSE:3` "Copyright (c) 2026 Sweet IME contributors" (the whole LICENSE is the upstream MIT file).
  - Data: `crates/engine/src/tech_terms.tsv:6-8` ("Sweet IME" entries; deleted with engine); `eval/everyday.tsv:1`, `eval/newwords.tsv:1` header comments naming `sweet-cli`; 5 recorded reports in `eval/baseline/` (`x86_64-xsmall-dev.txt:8`, `x86_64-xsmall-remeasured.txt:8` `runtime: sweet-zenz`; `own-x86_64-xsmall-dev-sweep.txt:1`, `own-xsmall-score-delta.txt:106`, `composer-equality.txt:2`).
  - User-facing strings: eval error "the report was recorded with the deleted sweet-zenz scorer…" (`crates/eval/src/compare.rs:65`), asserted by `crates/eval/tests/golden.rs:24`, `against.rs:164`.
  - Docs: README (9), `docs/evaluation.md` (42, incl. option tables citing `sweet_fcitx5::MITSUME_THRESHOLD_NATS` etc.), `docs/walkthrough.md` (12: a whole side-by-side "sweet-ime settings unchanged" procedure, steps 3 and 6, result row :711), `docs/m008-mitsume.md` (6).
- **Source**: SC1 grep output; `grep -o -E '\b(sweet|SWEET)_[A-Za-z0-9_]+'` over `crates/fcitx5`; files cited.
- **Confidence**: high
- **Why it matters here**: This is the full rename/delete inventory for M009 tasks; recorded baselines and the compare.rs error string are the non-obvious ones.

## Finding: SC1's pattern misses 81 sweet-derived lines, including symbols the charter says must not remain

- **Claim**: `git grep -i sweet` (same exclusions) has 421 lines vs SC1's 340. Not matched by SC1 but sweet-derived: `SweetContext` (Rust `lib.rs:3,189,265`, `ffi.rs:7,9,29,50,69,129,241`; C++ engine.cpp:49-93), `SweetState`, `SweetCandidateWord`, `SweetNotifyFn`, `Converter::Sweet` and its config value `"sweet"` (`config.rs:74,85,373`), `converter = sweet` in tests (`config_txt.rs:434,449,460,497`), the D-Bus harness removed-key scene (`dbus_harness.py:58-61,1011-1019`), eval comments (`cli.rs:93`, `hold_sweep.rs:110`, `mitsume_judge.rs:26`), `crates/mitsume/src/ime.rs:38` ("the sweet path"), stale `ffi.rs:20` doc ("loaded only for `converter = sweet`"), docs (`walkthrough.md:400,638,645,762`, many `m008-mitsume.md` rows). The rest are SCOWL English words (`bittersweet`, `sweet…` in `crates/input/src/english_words.txt`, legitimate) and engine `user_dict.rs` test data.
- **Source**: `git grep -n -i sweet … | grep -v -i -E '<SC1 pattern>'`.
- **Confidence**: high
- **Why it matters here**: Passing the SC1 grep is not sufficient for SC1's prose ("no … symbol … derived from sweet-ime"); `SweetContext`, `SweetState`, `SweetCandidateWord`, `Converter::Sweet` survive a grep-only rename. The removed-key compatibility scene (`converter = sweet` must warn once) is a deliberate user-facing literal "sweet" that needs a ruling.

## Finding: `Converter::Sweet` and `SWEET_*_NATS` still feed the evaluation's M006 adapter

- **Claim**: The IME no longer converts with sweet, but `sweet_fcitx5::Converter::Sweet` → `converter_thresholds` → `(SWEET_THRESHOLD_NATS, SWEET_STRONG_NATS) = (2.7, 1.39)` is the default for every non-`(Mitsume, Ime)` run in `crates/eval/src/cli.rs:97-101` (`default_thresholds`), asserted by `crates/fcitx5/tests/config_txt.rs:499-501`. `Settings` still has a `converter` field defaulting to `Mitsume` (`crates/fcitx5/tests/worker.rs:535`).
- **Source**: `crates/eval/src/cli.rs:80-112`; `crates/fcitx5/src/config.rs:50-90,370-379`.
- **Confidence**: high
- **Why it matters here**: Renaming these is behaviour-neutral only if the values and the M006-adapter default stay identical; SC2 (non-latency output identical to M008 default) is unaffected since the default run uses the Mitsume pair, but M006-adapter reports would change if a rename also changed values.

## Finding: The provenance check is built around the sweet-ime import and cannot simply drop the name

- **Claim**: `scripts/check-provenance.sh` checks (1) the only root commit is `e9c02cabf85b…` with message lines `Source: https://github.com/frost-1256/sweet-ime`, `Commit: aff073b6…`, `Version: v0.8.6` and upstream tree `37ff47ba…`; (2) LICENSE contains the "Sweet IME contributors" copyright line; (3) README mentions `sweet-ime` and `aff073b6…`. Git history is immutable, so (1) stays true unless the check is rewritten; (2) conflicts with "rewrite LICENSE"; (3) is satisfied by README's history section.
- **Source**: `scripts/check-provenance.sh:5-60`; `README.md:171-176`.
- **Confidence**: high
- **Why it matters here**: The rewrite must decide whether provenance keeps proving the historical import (via README history + git root) and what LICENSE's copyright line becomes. The script itself contains SC1 hits (`:27,42,57`) that SC1 does not exclude.

## Finding: Deleting `crates/engine` forces edits in gate scripts, allowlists and PR templates in the same change

- **Claim**: `scripts/privacy-tsv-allowlist.tsv:5-9` names `crates/engine/src/{emoji,english,net_slang,tech_terms,vrchat}.tsv`; check-privacy fails on allowlist rows whose file is not tracked. `scripts/check-privacy.sh:213-218` `REMOVED_PATHS` lists `crates/engine/src/{simeji,reports,session}.rs`, `session/`, `tests/session.rs` (stay valid as absent paths; could become `crates/engine/`). `scripts/tests/check-privacy-test.sh:81,144,167,223` writes fixtures into `crates/engine/src/` (`unnamed.tsv`, `simeji.rs`), which will need a different directory once `crates/engine/` is gone. Workspace deps `fst`, `memmap2` (`Cargo.toml:11-12`) are used only by sweet-engine and become unused. `.github/pull_request_template.md:9` and `.github/PULL_REQUEST_TEMPLATE/japanese.md:7` still list `crates/engine`, `crates/runtime`, `crates/dictc` (the latter two already deleted in M005/M008). `docs/evaluation.md:660-671` cites `crates/engine/src/...` files as slice sources (historic).
- **Source**: files cited; `git grep -n -E 'crates/engine|\.\./engine|engine/src'`.
- **Confidence**: high
- **Why it matters here**: LESSONS (005-own-runtime T006) records exactly this failure: a deletion left a stale allowlist row. The engine's `build.rs` reads `../input/src/english_words.txt` only for its own index; nothing else consumes its OUT_DIR outputs.

## Finding: The installed package ships nine notices; only `sweet-ime.txt` is sweet-derived and zenz is already gone

- **Claim**: `nix/package.nix:128-140` installs `licenses/{sweet-ime, english-words, sudachidict, dictionary-oss, mitsume-engine, mitsume-v1-nano, mitsume-single-kanji, mitsume-signs, ggml}.txt` (9 files, plus the bundle). No zenz notice is installed (`check-nix-output.sh` fails on `zenz*.txt`); README `### zenz（入れていません）`. `check-nix-output.sh:43-61` requires `sweet-ime.txt` and its header says "the nine notices". `meta.license = lib.licenses.mit`.
- **Source**: `nix/package.nix:125-158`; `scripts/check-nix-output.sh:5-16,43-61,70-83`.
- **Confidence**: high
- **Why it matters here**: Roadmap SC4 says "zenz CC BY-SA 4.0 when still shipped" — it is not shipped, so that clause is vacuous. Dropping `sweet-ime.txt` leaves 8 notices; the required list, the exemption at `:79-80`, and the forbidden-name pattern (`*sweet-ime*`) must be edited together.

## Finding: The build/test baseline for M009 is M008's passing project Verify on an identical product tree

- **Claim**: HEAD's non-`.project` tree equals 772fef4 (`git diff --stat 772fef4 40de134 -- . ':!.project'` empty). The ledger's last entry at 772fef4 is `result: pass`, exit 0, covering the Nix package build, output/inference-lib checks, `cargo test --workspace --locked`, the D-Bus harness and the privacy-check self-test.
- **Source**: `.project/archive/008-mitsume-conversion/build/verify-ledger.jsonl` (line 14).
- **Confidence**: high (cited, not re-run)
- **Why it matters here**: M009 starts from green; any failure during M009 is attributable to M009 changes.

## Apparent intent

- (inference) M009 is a mechanical rename + deletion milestone that should leave behaviour and evaluation output byte-identical — based on the roadmap's scope-out "rename and moves are behaviour-neutral" and that the IME already uses only `paths` from sweet-engine.
- (inference) After M009 the repository's only remaining sweet-ime link is historical attribution (git root import commit, README history section) — based on CHARTER SC1 wording and `check-provenance.sh` check (1).
- (inference) The renamed frontend probably becomes `fluentim-fcitx5` / `libfluentim_fcitx5.a` / `fluentim_*` C ABI / `FLUENTIM_TEST_DBUS_CONFIG`, matching the existing `fluentim-*` crate and `FLUENTIM_*` env conventions (`FLUENTIM_MITSUME`, `FLUENTIM_DATADIR`, `FLUENTIM_TEST_*`) — no artifact states the target names.

## Open questions for define

- Which README section is "README.md's history section" for SC1 (no heading named history; candidate `### sweet-ime` under `## 出典とライセンス`, lines 171-176), and may the intro line 7 ("sweet-ime（MIT）のソースを土台にしています") stay or move there?
- Must the sweet-derived names SC1's grep does not match (`SweetContext`, `SweetState`, `SweetCandidateWord`, `SweetNotifyFn`, `Converter::Sweet`) also be renamed? (Recommended by SC1's prose "no … symbol".)
- Does the removed-config-key scene keep accepting the literal old value `converter = sweet` (warn-once compatibility in `config_txt.rs` and the D-Bus harness), or is the test reworded to another value?
- Recorded data with SC1 hits (5 `eval/baseline/*.txt` lines incl. `runtime: sweet-zenz` headers, `eval/everyday.tsv`/`newwords.tsv` header comments, and the eval error string "deleted sweet-zenz scorer"): edit the records, or rule an exclusion? Editing baselines changes "read-only records"; SC1's exclusions do not cover them.
- What does LICENSE become (fluentim's own MIT with which copyright holder), and does the upstream MIT text survive only in README's history section, as the roadmap says?
- Which fluentim crate receives `paths` (new crate, `fluentim-fcitx5` itself, or `fluentim-log` with a check-privacy edit), and is the unused user romaji table (`romaji.tsv`) dropped?
- Is `docs/walkthrough.md`'s side-by-side sweet-ime check (steps 3, 6) deleted or reworded generically?
- Target names for the renamed crate, library, header, C ABI prefix and env var (not stated anywhere).

## Blocked areas

- Runtime behaviour (build, cargo tests, D-Bus harness, evaluation) — not executed by owner instruction; status is cited from the M008 ledger at 772fef4 on an identical product tree.
