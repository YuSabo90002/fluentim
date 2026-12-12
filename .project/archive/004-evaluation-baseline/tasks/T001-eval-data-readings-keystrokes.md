---
id: T001
title: 評価クレートの土台を作る — 評価データの固定取得、UD GSD の読みの復元、ローマ字の打鍵の生成と往復検査、手で確かめた標本、オフラインの評価コマンド（header と data）
wave: 1
deps: []
status: done
agent: build_T001
base: a7bfd30ccac2012d25b2385c457f16f1deed7c37
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - crates/eval/Cargo.toml
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/report.rs
  - crates/eval/src/machine.rs
  - crates/eval/src/corpus/mod.rs
  - crates/eval/src/corpus/ud_gsd.rs
  - crates/eval/src/corpus/ita.rs
  - crates/eval/src/corpus/ajimee.rs
  - crates/eval/src/corpus/mozc.rs
  - crates/eval/src/reading.rs
  - crates/eval/src/keys.rs
  - crates/eval/src/subset.rs
  - crates/eval/src/sample.rs
  - crates/eval/tests/keystrokes.rs
  - crates/eval/tests/reading_rebuild.rs
  - crates/eval/tests/reading_sample.rs
  - eval/ud-gsd-reading-sample.tsv
  - scripts/privacy-tsv-allowlist.tsv
  - nix/eval-data.nix
  - nix/eval.nix
  - flake.nix
---

# T001 — 評価クレートの土台を作る — 評価データの固定取得、UD GSD の読みの復元、ローマ字の打鍵の生成と往復検査、手で確かめた標本、オフラインの評価コマンド（header と data）

## Context

Milestone M001 evaluation-baseline (INTENT.md: SC1–SC5, E1–E9, N1–N6 bind every task; read it fully). The program SYNTHESIS (.project/SYNTHESIS.md § Evaluation corpus set, § AJIMEE-Bench pinning) settles the data: UD Japanese GSD at commit `33e7310b58308e85fd2b33a2fc3ef3e434f821c7` (CC BY-SA 4.0; train 7,050 / dev 507 / test 543 sentences) is the typing-replay corpus; AJIMEE-Bench JWTD_v2/v1/evaluation_items.json at azooKey/AJIMEE-Bench commit `401666cd56d1a570c2021798b64b6da4396bfd45`, sha256 `e9eb668fd6aa14b1e26436f429b5550108af0a1dfd443b8cea0bcb3ab3028fca` (CC BY-SA 3.0, 200 items, fields `index`, `context_text`, `input` katakana, `expected_output` list); Mozc src/data/test/quality_regression_test/{oss,regression}.tsv at google/mozc commit `2b9916deb8204f121a91e6ddad7bf88f0567d706` (BSD-3; columns label, key (hiragana), value, command); the ITA corpus mmorise/ita-corpus at commit `994844bcac6925c900fd4ab45beab11b0b9ea7bd` (Unlicense; `*_transcript_ruby_utf8.txt`, inline ruby like `旅行(りょこう)`) as a smoke test of the keystroke generator. All four are Nix fixed-output fetches (commit + sha256), never fetched at run time (N1). UD GSD typed readings are rebuilt by rule from each token's MISC `UnidicInfo` (lForm, lemma, orth, orthBase, pron): kana orth as is, lForm for uninflected words, lForm stem plus orth okurigana for inflected words, pron as a cross-check (pron writes ー for long vowels and ワ/エ for the particles は/へ); `BunsetuBILabel` gives bunsetsu ground truth. These rules are untested — this task is the wave-1 burn-down of that risk. This task creates the fluentim-owned evaluation crate and the evaluation command; it prints the header and data sections only (T002 adds the replay, T003 the rest).

## Approach

- New crate `crates/eval`, package `fluentim-eval`, `[lib] name = "fluentim_eval"`, binary `fluentim-eval`; add it to the workspace members in `Cargo.toml` and update `Cargo.lock` offline. Use only crates already in `Cargo.lock` (`sweet-engine` for the composer, `anyhow`, `serde`, `serde_json`); a new external crate would change check-privacy check 5 (`scripts/privacy-allowlist.tsv`), which this milestone does not touch.
- Own code only (CHARTER SC1): write the generator, rebuild, parsers and PRNG from the data definitions; copy nothing from sweet-ime, `crates/cli` (`sweet-cli`, incl. `ajimee.rs`) or `crates/engine/src/romaji.rs::display_romaji`.
- Engine untouched (N3): no file under `crates/engine`, `crates/zenz`, `crates/rule`, `crates/input`, `crates/fcitx5`, `crates/dictc`, `crates/cli` or `nix/package.nix` changes. The `.#fluentim` package keeps its outputs (`scripts/check-nix-output.sh` requires no `$out/bin`), so the command is a separate package.
- Privacy and side effects: crates/ sources must not contain `Command::new`, network APIs or the words check-privacy check 3 bans (`scripts/check-privacy.sh` lines 28–45; block comments count). The command writes no file; it only reads the data, the assets and the sample, and prints. No user input log, no `*.jsonl`. AJIMEE JSON is parsed only in `crates/eval/src/corpus/ajimee.rs`.
- Nix: `nix/eval-data.nix` fetches the four sources (sparse or single-file fetches are fine; compute each sha256 once with a fake-hash build and pin it) and lays them out per the Interface contract with each licence file. `nix/eval.nix` builds the binary (e.g. `rustPlatform.buildRustPackage` over the workspace with `-p fluentim-eval`, `cargoLock.lockFile = ../Cargo.lock`) and bakes in the `eval-data` path, `.#fluentim`'s `share/fluentim` path, the sample file and the flake revision. `flake.nix` exposes `packages.<system>.eval-data`, `packages.<system>.eval` and `apps.<system>.eval`; leave `packages.<system>.fluentim`/`default`, the overlay and the devShell as they are.
- Header (`crates/eval/src/machine.rs`): `machine:` is the CPU model name from `/proc/cpuinfo` (first `model name`, else `unknown`); `isa:` is `std::env::consts::ARCH`; `feature path:` mirrors sweet-zenz's own dispatch without changing it (`crates/zenz/src/kernels.rs:154-165`: `avx2+fma` when both `avx2` and `fma` are detected on x86_64, otherwise `generic`; aarch64 is `generic`); `emulation:` from `FLUENTIM_EVAL_EMULATION`; `model:` labels small `(uncalibrated)` (thresholds 3.0/1.39 were measured on xsmall).
- CLI (`cli.rs`): parse every option of the contract now; options that take effect later (`--threads`, `--latency-passes`, `--compare`) are accepted and recorded in `args:`. `args:` is canonical (fixed option order, every option spelled out).
- Reading rebuild (`reading.rs`), E4: a sentence whose reading cannot be rebuilt — a token with a missing or non-kana reading (digits, Latin letters, symbols the composer cannot type), a cross-check against pron that fails, or a character the generator cannot type — is excluded whole and counted by reason; never replayed partially. Gold text is the concatenation of token forms of a non-excluded sentence.
- Keystroke generator (`keys.rs`), E5 ruling (verbatim, held-out): "Kana are normalised to the hiragana the user would type (katakana → hiragana, long-vowel ー kept, half-width forms widened) before romaji generation; ん before a vowel or y is typed as `nn`, っ as a doubled consonant; every generated line must round-trip through the composer to the same reading." Punctuation is typed as the composer maps it (e.g. `.` → 。, `,` → 、, `-` → ー). The round-trip check feeds the keys through `sweet_engine::romaji::Composer` (`push` per char, `flush`, `kana()`), the composer `InputMachine` uses (`crates/input/src/lib.rs:503-506`). Record per-token key ends (`TokenSpan`) for T002's keystrokes-until-flush.
- Seeded selection (`subset.rs`): a small own PRNG (e.g. splitmix64) seeded by `--seed`; no `HashMap` iteration anywhere in output paths (use `Vec`/`BTreeMap`) so the report is deterministic (E2). Initial `Reduced` sizes: 60 UD GSD test sentences, 50 AJIMEE items, 100 Mozc rows (T004 may resize after timing qemu). `Smoke`: the first 10 ITA recitation sentences for typing, the first 5 AJIMEE items, the first 10 Mozc rows.
- Hand-checked sample (`eval/ud-gsd-reading-sample.tsv`, `sample.rs`): 50 non-excluded UD GSD test sentences picked with the default seed. Columns `sent_id`, `text`, `rebuilt`, `checked`; `checked` is written per sentence from the text itself (how a user would type it), never copied from `rebuilt`. Leading `#` lines carry the source (UD Japanese GSD, commit, URL), the licence (CC BY-SA 4.0, with the change made: readings added), how the sentences were picked, who checked them, and `# agreement: <a>/<n> (<pct>%)`. The command recomputes agreement by comparing `checked` with the current rebuild output and prints `reading sample: …`. Add one row for this file to `scripts/privacy-tsv-allowlist.tsv` with a reason, and correct that file's header comment that says every listed file comes from upstream sweet-ime. Strict `scripts/check-privacy.sh` must pass (LESSONS.md: run it in strict mode, not `CHECK_PRIVACY_SCOPE=generated`).
- Data section: per UD split `sentences`/`excluded` (+ one line per exclusion reason), bunsetsu count, ITA lines, AJIMEE items, Mozc rows per file, `keystroke lines: <n>, round-trip failures: <n>` over every generated line (UD GSD all splits, ITA, typable AJIMEE readings), and the sample line. Data-section counts are always over the full corpora, whatever `--subset` is.
- Tests: `crates/eval/tests/keystrokes.rs` pins E5 (katakana → hiragana, ー kept, half-width widened, ん before a vowel and before y as `nn`, っ doubled, punctuation, round-trip of each case); `crates/eval/tests/reading_rebuild.rs` pins each rebuild rule and each exclusion reason on self-written CoNLL-U fixture lines (do not paste corpus text); `crates/eval/tests/reading_sample.rs` is `#[ignore = "needs data"]`, reads `FLUENTIM_EVAL_DATA`, and asserts that the sample's recorded agreement line and `rebuilt` column equal the current rebuild over the real data and that round-trip failures are 0.

- Owner ruling 2026-12-11 on the hand-checked sample (SC2): "係が書き、あなたがあとで抽き取り確認（推奨）" — the coder writes the sample readings independently from each sentence's text (never copied from the rebuild output) and records itself as checker; the owner spot-checks a few rows before shipping, so keep the sample file small and easy to read (sentence, independent reading, rebuilt reading, agree yes/no).

## Interface contract

- Evaluation command (CLI): `fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--data <dir>] [--assets <dir>] [--compare <file>]`. Defaults: `xsmall`, `full`, seed `20261211`, threads `8`, latency passes `3`. `--data` defaults to the `eval-data` store path and `--assets` to `.#fluentim`'s `share/fluentim` directory (holding `system.dict` and `zenz-v3.1-{xsmall,small}/`), both baked in by `nix/eval.nix`. `--compare <file>` reruns with the `args:` recorded in that file's header but without the latency pass, compares the comparable parts, prints `compare: identical` and exits 0, otherwise prints the differing lines and exits 1. Usage errors exit 2, runtime errors exit 1, each with one stderr line. Progress goes to stderr only; stdout carries only the report.
- Report format (stdout, UTF-8, LF): each section starts with a line `== <name> ==`, in the order `header`, `data`, `typing`, `conversion`, `distributions`, `memory`, `latency`; `latency` is last and absent when `--latency-passes 0`. Header lines are `key: value`: `tool: fluentim-eval`, `commit: <git rev>`, `machine: <CPU model name>`, `isa: x86_64|aarch64`, `feature path: avx2+fma|generic`, `emulation: none|qemu-aarch64`, `model: zenz-v3.1-xsmall` or `model: zenz-v3.1-small (uncalibrated)`, `seed: <u64>`, `subset: full|reduced|smoke`, `args: <canonical options reproducing the run, without --data/--assets/--compare>`. No timestamp and no filesystem path appears anywhere in the report. The comparable part is every line after the header section up to `== latency ==` (or the end). Rates print as percentages with 2 decimals (`12.34%`), distribution summaries with 3 decimals, counts as integers.
- Fixed line prefixes: data — `ud-gsd <train|dev|test> sentences: <n>`, `ud-gsd <split> excluded: <n>`, `keystroke lines: <n>, round-trip failures: <n>`, `reading sample: <a>/<n> agree (<pct>%)`; typing — `keystrokes: <n>, judgments: <n>, dropped: <n>`, `wrong-commit rate: <pct>%`, `hold rate: <pct>%`, `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`; latency — `passes: <n>`, `threads: <n>`, `judgment p50: <x.xx> ms`, `judgment p95: <x.xx> ms`.
- `fluentim_eval::corpus::TypedLine { pub id: String, pub gold: String, pub reading: String, pub keys: String, pub tokens: Vec<TokenSpan> }` and `fluentim_eval::corpus::TokenSpan { pub gold_end: usize, pub key_end: usize }` (byte ends in `gold` and `keys`, ascending, the last equal to the full lengths). `keys` is printable ASCII and round-trips to `reading` through `sweet_engine::romaji::Composer`.
- `fluentim_eval::corpus::typing_lines(data: &Path, subset: Subset, seed: u64) -> anyhow::Result<Vec<TypedLine>>`: `Full` = every non-excluded UD GSD test sentence, `Reduced` = `subset::pick` of them, `Smoke` = the first 10 ITA recitation sentences; corpus order.
- `fluentim_eval::subset::Subset { Full, Reduced, Smoke }`, `fluentim_eval::subset::Corpus { UdGsdTest, Ajimee, Mozc }` and `fluentim_eval::subset::pick(subset: Subset, seed: u64, corpus: Corpus, len: usize) -> Vec<usize>`: ascending indices into a corpus of `len` items; `Full` = all, `Smoke` = the first few in corpus order, `Reduced` = a seeded pick whose size per corpus is a `pub const` in `crates/eval/src/subset.rs`.
- `fluentim_eval::corpus::ajimee::load(data: &Path) -> anyhow::Result<Vec<AjimeeItem>>`, `AjimeeItem { pub index: String, pub context: String, pub reading: String, pub expected: Vec<String> }` (`reading` already normalised to hiragana).
- `fluentim_eval::corpus::mozc::load(data: &Path) -> anyhow::Result<Vec<MozcRow>>`, `MozcRow { pub file: String, pub label: String, pub key: String, pub value: String, pub command: String }` (`file` is `oss` or `regression`; `oss` rows first, each file in line order).
- `packages.<system>.eval-data` (`nix/eval-data.nix`): fixed-output fetches (commit + sha256) laid out in the store path as ud-gsd/ja_gsd-ud-{train,dev,test}.conllu, ajimee/evaluation_items.json, mozc/oss.tsv, mozc/regression.tsv and ita/ (the ITA ruby transcript files), each source's licence file beside its data.
- `packages.<system>.eval` (`nix/eval.nix`) with `bin/fluentim-eval`, and `apps.<system>.eval`, so `nix run .#eval -- <args>` runs it.
- `packages.x86_64-linux.eval-aarch64` with `bin/fluentim-eval-aarch64`: an aarch64 build of fluentim-eval run under Nix's qemu-aarch64 user emulation, taking the same options with the same data and assets; and `apps.x86_64-linux.eval-aarch64`.
- The header's `emulation:` value comes from the run-time environment variable `FLUENTIM_EVAL_EMULATION` (unset → `none`); `commit:` comes from the flake revision baked in at build time (`self.rev`, else `self.dirtyRev`, else `unknown`).

## Intent coverage

- SC2

## Acceptance criteria

1. (SC2) `unshare -rn "$(nix build .#eval --no-link --print-out-paths)/bin/fluentim-eval" --subset smoke --latency-passes 0` prints `== header ==` and `== data ==` with `ud-gsd test excluded: <n>` (and train/dev), `keystroke lines: <n>, round-trip failures: 0` with n > 0, and `reading sample: <a>/<n> agree (<pct>%)` matching the `# agreement:` line of the committed `eval/ud-gsd-reading-sample.tsv`.
2. (E5, held-out) `crates/eval/tests/keystrokes.rs` pins the ruling "Kana are normalised to the hiragana the user would type (katakana → hiragana, long-vowel ー kept, half-width forms widened) before romaji generation; ん before a vowel or y is typed as `nn`, っ as a doubled consonant; every generated line must round-trip through the composer to the same reading", one test per case, each asserting the round-trip through `sweet_engine::romaji::Composer`.
3. (E4) `crates/eval/tests/reading_rebuild.rs` shows each rebuild rule (kana orth, lForm, lForm stem + okurigana, pron cross-check) and that a sentence with a missing or non-kana reading or an untypable character is excluded whole and counted under its reason.
4. (E2) The header names `seed:` and `subset:`; two runs print identical bytes; the four data sources come from `nix/eval-data.nix` fixed-output fetches with commit and sha256, and the command runs with networking disabled (N1).
5. (SC4 contribution, N4) The sample file carries the UD GSD CC BY-SA 4.0 notice and source; it has its own row in `scripts/privacy-tsv-allowlist.tsv`; `scripts/tests/check-privacy-test.sh` and strict `scripts/check-privacy.sh` pass; no `*.jsonl` is added.
6. (N3) No file outside this task's `files` changes; `.#fluentim` still has no `bin/`.

## Verify

```bash
set -o pipefail; test -f crates/eval/tests/keystrokes.rs && test -f eval/ud-gsd-reading-sample.tsv && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test keystrokes --test reading_rebuild && data=$(nix build .#eval-data --no-link --print-out-paths) && FLUENTIM_EVAL_DATA="$data" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test reading_sample -- --ignored && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --subset smoke --latency-passes 0 > "$t/1.txt" && unshare -rn "$ev/bin/fluentim-eval" --subset smoke --latency-passes 0 > "$t/2.txt" && cat "$t/1.txt" && cmp "$t/1.txt" "$t/2.txt" && grep -qx '== data ==' "$t/1.txt" && grep -Eq '^seed: [0-9]+$' "$t/1.txt" && grep -Eq '^ud-gsd test excluded: [0-9]+$' "$t/1.txt" && grep -Eq '^keystroke lines: [1-9][0-9]*, round-trip failures: 0$' "$t/1.txt" && a=$(grep -Eo '^reading sample: [0-9]+/[0-9]+' "$t/1.txt" | grep -Eo '[0-9]+/[0-9]+') && grep -Eq "^# agreement: $a " eval/ud-gsd-reading-sample.tsv && grep -q 'CC BY-SA 4.0' eval/ud-gsd-reading-sample.tsv && grep -q '^eval/ud-gsd-reading-sample.tsv	' scripts/privacy-tsv-allowlist.tsv && test ! -e "$(nix build .#fluentim --no-link --print-out-paths)/bin" && nix develop -c bash scripts/tests/check-privacy-test.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-11 — created by planner
- 2026-12-11 — build_T001: implemented crate `crates/eval` (fluentim-eval; lib modules cli, report, machine, corpus/{mod,ud_gsd,ita,ajimee,mozc}, reading, keys, subset, sample; bin prints `== header ==` and `== data ==`), workspace member + Cargo.lock (offline; deps anyhow, serde_json, sweet-engine only), `nix/eval-data.nix` (UD GSD 33e7310b… sha256-yqEE9hIl…, AJIMEE evaluation_items.json at 401666cd… with the pinned sha256 e9eb668f… (matched), Mozc 2b9916de… sparse quality_regression_test sha256-EDBWbgBP…, ITA 994844bc… sha256-bD0LssI3…), `nix/eval.nix` (buildRustPackage -p fluentim-eval; bakes eval-data, .#fluentim share/fluentim, the sample and the flake rev), `flake.nix` (packages eval-data/eval, apps eval; fluentim/default/overlay/devShell untouched), tests keystrokes (13), reading_rebuild (8), reading_sample (2, ignored, needs data), sample TSV, TSV allowlist row + corrected header comment. eval-aarch64 and --compare are left to T004/T003 (their files/contracts); --compare/--threads/--latency-passes are parsed and the latter two recorded in `args:`.
- 2026-12-11 — build_T001 notes: AJIMEE-Bench has no LICENSE file at 401666cd; its README.md (states CC BY-SA 3.0) is installed as ajimee/README.md. ITA licence file is LICENCE.txt. Stem rule falls back to the lemma's okurigana when lForm does not end with orthBase's (potential verbs such as 楽しめ/楽しめる with lForm タノシム). Data (full): test 543 sentences, 215 excluded (digits 94, latin 37, symbol 29, pron-mismatch 54, missing-reading 1); keystroke lines 5192, round-trip failures 0. Sample: 50 test sentences, `checked` written from the text before comparing; agreement 48/50 (96.00%); after the comparison I fixed one typo of my own in test-s284 (もとうしゅ → もととうしゅ for 元党首), the two disagreements (四重奏 しじゅうそう vs よんじゅうそう + 日本 にほん/にっぽん; 外海 がいかい vs そとうみ) are left as written. Observation for T002: UD GSD forms use ASCII `,` `!` `?` (gold keeps them per contract) while the composer types 、！？, so gold/commit comparison must account for it. Mozc rows may carry a 5th column (rank), not part of MozcRow.
- 2026-12-11 — build_T001 Verify (coder preview via dispatch_driver verify): fail, exit 1, only at the last step. Every earlier step passed: keystrokes 13/13, reading_rebuild 8/8, reading_sample --ignored 2/2, `.#eval` built, two `unshare -rn` smoke runs byte-identical with `keystroke lines: 5192, round-trip failures: 0` and `reading sample: 48/50 agree (96.00%)` matching `# agreement: 48/50 (96.00%)`, CC BY-SA 4.0 notice and allowlist row present, `.#fluentim` has no bin/, check-privacy-test 55/55 ok. Strict `scripts/check-privacy.sh` fails only check 1 (tree): `git status --porcelain` in the verify sidecar lists the task patch as staged-but-uncommitted (M/A entries), which strict mode rejects by design; checks index/code/crates/deps are all ok. The sidecar (dispatch_driver fill_verify_sidecar, also used for landing) stages the patch without committing, so the strict tree check cannot pass there from any change inside this task's files.
- 2026-12-11 — build_T001 blocked: Verify's final strict `check-privacy.sh` requires a clean `git status`, but the verify/landing sidecar holds the task patch staged and uncommitted; fixing this needs a change outside the task (Verify text or how the strict check is run, e.g. after the landing commit), which the coder must not make. NEEDS-ORCHESTRATOR: should the strict privacy check run against the committed landing (or with its tree check satisfied by committing the patch in the sidecar), given LESSONS forbids CHECK_PRIVACY_SCOPE=generated? — readings: (a) orchestrator runs strict check-privacy after the landing commit and amends Verify accordingly; (b) Verify keeps strict mode but the sidecar commits the patch first; (c) Verify uses CHECK_PRIVACY_ONLY=index,code,crates,deps plus a separate clean-tree check after landing.
- 2026-12-11 — Orchestrator answer: a task Verify runs in a sidecar that holds the task patch uncommitted, so strict `check-privacy.sh` (check 1 requires an empty `git status`) cannot pass there by construction; the script documents `CHECK_PRIVACY_SCOPE=generated` for exactly this case and still runs the index/code/crates/deps checks. Task Verify uses the generated scope; the strict, clean-tree run stays in PLAN.md Project verify at ship (as in M002/M003). LESSONS.md asks for the strict check in Verify only when a task changes scripts/check-privacy.sh itself, which T001 does not. Documented plan defect repaired in T001 and T005 Verify — PLAN.md Project verify; scripts/check-privacy.sh header (検査 1, CHECK_PRIVACY_SCOPE=generated). The attempt-1 work (tracked diff + new files) was preserved outside the repo and is restored onto the new base for the retry.
- 2026-12-11 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: reading UD GSD test
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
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
