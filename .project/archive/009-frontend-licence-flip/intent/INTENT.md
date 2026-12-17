# Intent — fluentim M009 frontend-licence-flip (no sweet-ime code, naming or notice remains)

<!-- Written by /gsd-path-define. Every downstream agent reads this first.
     Constraints and vetoes here override everything downstream. -->

Lane: milestone   <!-- derived from ROADMAP.md M009 (re-slice approved 2026-12-17, checkpoint 3661759); the entry lists no open questions, so planning follows define directly -->

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 IME, installed package, evaluation command

## Summary

The fcitx5 addon, its C ABI, the settings crate, the static library, the header and the test environment variable carry fluentim names instead of sweet-ime names; the read-only `paths` functions the IME uses move into a new `fluentim-paths` crate and the sweet-engine crate (`crates/engine`, its `build.rs` and embedded tables) is deleted. LICENSE becomes fluentim's own MIT notice (`Copyright (c) 2026 YuSabo90002`), the installed `licenses/sweet-ime.txt` is dropped, the upstream MIT notice stays only in README's history section (`### sweet-ime` under `## 出典とライセンス`), and the provenance, Nix output and privacy checks, README and docs are rewritten to match. Behaviour does not change: the evaluation's non-latency output stays byte-identical to M008's default, the D-Bus harness passes, and the program's final comparison against the recorded baseline reads M008's committed quiet-host measurement.

## Problem

After M008 the IME converts with the embedded Mitsume, but sweet-ime still shows everywhere: 340 lines in 62 files hit the charter SC1 grep (fcitx5 C++ 86, docs 60, fcitx5 Rust 43), the addon exports `sweet_*` C functions from `libsweet_fcitx5.a` built from the `sweet-fcitx5` crate, `SweetContext`/`SweetState`/`SweetCandidateWord`/`SweetNotifyFn` and `Converter::Sweet` remain, the IME still depends on the sweet-engine crate for three `paths` functions, LICENSE and the installed `sweet-ime.txt` carry the upstream notice, and `check-provenance.sh` requires the sweet-ime import. The program (charter SC1) cannot finish until none of that remains.

## Users

The owner (single developer and daily user of fluentim on x86_64-linux fcitx5). Daily typing, the existing `config.txt` and input log must keep working unchanged.

## Success criteria

1. Search space: the repository tree at HEAD minus the charter's exclusions plus the 2026-12-17 correction (`':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline'`). Checks: `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . <exclusions>` and `git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET' -- . <exclusions>` print only lines inside README.md's history section (the `### sweet-ime` subsection under `## 出典とライセンス`, up to the next heading), and that section keeps the upstream MIT notice (`Copyright (c) 2026 Sweet IME contributors`); `crates/engine` does not exist; no Cargo workspace member, package name or Nix flake attribute contains `sweet`; the committed reports under `eval/baseline/` are byte-unchanged from M008. Absent = all of these hold.
2. The evaluation command built at HEAD reproduces M008's default byte for byte apart from latency: `--compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical` and the committed dev sweep command reproduces `eval/baseline/m008-mitsume-dev-sweep.txt` byte for byte; and the file-only `--default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` output equals `eval/baseline/m008-default-check.txt` and ends `verdict: pass` (wrong-commit not higher, AJIMEE not lower, judgment p95 not higher than the recorded baseline; p95 from M008's quiet-host T009 measurement, not re-measured).
3. In the fcitx5 IME installed from the renamed Nix package, the addon `fluentim` loads, converts through Mitsume and commits; the D-Bus harness passes with `FLUENTIM_TEST_DBUS_CONFIG` (the old `SWEET_TEST_DBUS_CONFIG` no longer exists); and `config.txt` and the input log are read and written at exactly the same paths as in M008 (`$XDG_CONFIG_HOME/fluentim/config.txt`, default `~/.config/fluentim/config.txt`; the input log under `$XDG_STATE_HOME/fluentim`), checked by a test.
4. The installed package contains no `licenses/sweet-ime.txt` and keeps every other notice M008 ships (`mitsume-engine.txt`, `mitsume-v1-nano.txt`, `mitsume-single-kanji.txt`, `mitsume-signs.txt`, `ggml.txt`, `dictionary-oss.txt`, `sudachidict.txt`, `english-words.txt`); LICENSE is MIT with `Copyright (c) 2026 YuSabo90002` and no sweet-ime notice; the rewritten `scripts/check-provenance.sh`, `scripts/check-nix-output.sh` and strict `scripts/check-privacy.sh` pass.
5. The flake builds `.#fluentim` and `.#eval` for x86_64-linux with CPU only, and `scripts/check-inference-libs.sh` passes on the installed package (no external inference library other than the pinned mitsume-engine with its ggml, charter correction 2026-12-16).

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | empty | criterion SC1 | Owner ruling "決まった grep で確かめる (推奨)": absence is bounded to the stated search space and checks (two `git grep` patterns, `crates/engine` absent, no `sweet` in Cargo members/package names or Nix attributes); absent = no line outside README's history section |
| E2 | SC1 | boundary | criterion SC1 | Owner ruling "### sweet-ime を履歴の節にする (推奨)": the history section is the `### sweet-ime` subsection under `## 出典とライセンス` up to the next heading; README line 7's sweet-ime sentence moves into it and the intro keeps only a pointer to 出典とライセンス |
| E3 | SC1 | encoding | criterion SC1 | Case: the charter pattern is case-insensitive (`-i`); the symbol pattern `\bSweet[A-Z]|Converter::Sweet|SWEET` is case-sensitive so ordinary words are not matched; both run over the same search space |
| E4 | SC1 | empty | criterion SC1 | Owner ruling "報告は残し、除外を足す (推奨)" (charter correction 2026-12-17): `eval/baseline/` reports are excluded and byte-unchanged; owner ruling "M009 で 2 つのファイルを消す (推奨)": `eval/everyday.tsv` and `eval/newwords.tsv` are deleted (DOCS-AUDIT #1, #2) |
| E5 | SC2 | idempotency | criterion SC2 | Owner ruling "測り直さず M008 の記録を使う (推奨)": non-latency output is proven identical by the reduced `--compare` and the byte-identical dev sweep re-run; latency p95 is read from M008's committed quiet-host report by the file-only `--default-check`; no quiet-host session in M009 |
| E6 | SC2 | precision | criterion SC2 | `Converter::Sweet` is renamed (owner ruling "すべて改名する (推奨)", name `Converter::Previous` under "この案で進める (推奨)") with its values 2.7 / 1.39 unchanged, so the M006 adapter's defaults and every reproducible report stay byte-identical |
| E7 | SC3 | idempotency | criterion SC3 | Owner ruling "置き場所は変えず、使っていない機能は消す (推奨)": `config.txt` and the input log keep exactly M008's paths (a test pins the resolved paths under set and unset `XDG_*` variables); the unused `romaji.tsv` read/write functions and `zenz_file` are deleted, not moved |
| E8 | SC3 | adjacency | criterion SC3 | Owner ruling "今のまま警告する (推奨)": a `config.txt` still carrying `converter = sweet` (or `zenz_model`) keeps loading with one warning line per removed key, as in M008; tests and the harness keep that literal value |
| E9 | SC3 | empty | criterion SC3 | The test environment variable is renamed to `FLUENTIM_TEST_DBUS_CONFIG`; `SWEET_TEST_DBUS_CONFIG` is not read anywhere (SC1's grep) |
| E10 | SC4 | empty | criterion SC4 | `licenses/sweet-ime.txt` is absent and the other eight notices are present; `check-nix-output.sh` fails with one `NG` line naming a missing notice |
| E11 | SC5 | none | dismissed | Build and link checks have no data shape beyond SC5's stated commands; aarch64 is out of the program (charter correction 2026-12-12) |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC1 | drop the upstream sweet-ime MIT attribution from the repository while removing its code | criterion SC1 | README's history section keeps the upstream MIT notice (copyright line, source URL, commit) |
| N2 | SC2 | silently change what the owner sees or commits while typing (the rename and moves are behaviour-neutral) | criterion SC2 | Byte-identical evaluation output plus the passing D-Bus harness (SC3); any changed harness line or user-visible message is listed in the docs with its reason |
| N3 | SC3 | move, lose or newly create the owner's `config.txt`, input log or other per-user files | criterion SC3 | Same paths as M008, pinned by a test; no new per-user file |
| N4 | SC4 | loosen a privacy or provenance rule while rewriting the gate scripts in the same milestone | judgment | The reviewer checks `scripts/check-privacy.sh` and `scripts/check-provenance.sh` diffs only rename paths, add the `fluentim-paths` allowance (env reads of `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`, no file-write API) and drop the sweet-ime-specific checks, with no other rule removed or widened |
| N5 | SC5 | build or load any inference library other than the pinned mitsume-engine with its ggml, or fetch one at build or run time | criterion SC5 | `scripts/check-inference-libs.sh` on the installed package and `Cargo.lock`; Nix inputs pin one revision |

## Scope: in

- Rename the `sweet_*` C ABI functions, `cpp/sweet_ime.h`, `libsweet_fcitx5.a`/the `sweet-fcitx5` crate and `SWEET_TEST_DBUS_CONFIG` to fluentim names — owner ruling "この案で進める (推奨)": crate `fluentim-fcitx5`, library `libfluentim_fcitx5.a`, C ABI prefix `fluentim_`, header `cpp/fluentim.h`, types `FluentimContext` etc., environment variable `FLUENTIM_TEST_DBUS_CONFIG`, `Converter::Sweet` → `Converter::Previous`; the evaluation crate follows the renamed settings crate
- Rename the sweet-derived names the SC1 grep does not match (`SweetContext`, `SweetState`, `SweetCandidateWord`, `SweetNotifyFn`, `Converter::Sweet`) with values unchanged
- Create `fluentim-paths` holding the read-only `config_dir`/`config_file`/`data_dir`/`modified` (same paths), add its `scripts/check-privacy.sh` allowance, delete the unused `romaji.tsv` read/write functions and `zenz_file`, and delete the sweet-engine crate (`crates/engine`, `build.rs`, embedded tables) with the allowlist rows, PR template entries and test fixtures that name it
- Rewrite LICENSE (MIT, `Copyright (c) 2026 YuSabo90002`), `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, the `scripts/check-privacy.sh` engine-path references and the installed notices in one step; drop the installed `licenses/sweet-ime.txt`; keep the upstream MIT notice in README's history section
- Reword code and comments that name the previous scorer as "sweet-zenz" (e.g. the eval's read-only-record error) without changing behaviour or any committed report
- Delete `eval/everyday.tsv` and `eval/newwords.tsv` (DOCS-AUDIT #1, #2)
- Update README and docs for the own engine, Mitsume conversion, the evaluation command and the third-party data notices: DOCS-AUDIT fix-doc #12–#22, delete the walkthrough's side-by-side sweet-ime comparison steps (3 and 6), move README line 7's sweet-ime sentence into the history section
- The final program comparison against the recorded baseline (SC2, file-only `--default-check`)

## Scope: out (vetoes)

- Behaviour changes to judgment or conversion — "rename and moves are behaviour-neutral" (ROADMAP M009)
- Rebuilding or curating third-party data (charter veto)
- Editing or re-measuring any committed report under `eval/baseline/` — "報告は残し、除外を足す (推奨)"; "測り直しは最小限で"
- A quiet-host latency session — "測り直さず M008 の記録を使う (推奨)"
- Moving `config.txt`, the input log or any per-user file — "置き場所は変えず、使っていない機能は消す (推奨)"
- Network access, learning from the user, user dictionaries, file writes outside the input log writer (charter privacy veto)
- External inference libraries other than the pinned mitsume-engine with its ggml; GPU inference; aarch64 work (charter)

## Constraints

- Linux x86_64 only, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake, CPU only (charter, as corrected 2026-12-12)
- External inference libraries stay vetoed except the pinned mitsume-engine with its ggml (charter corrections 2026-12-15, 2026-12-16)
- Third-party data keep their licences and attribution (Mozc, SudachiDict, Mitsume, Unicode, ggml, SCOWL)
- No network access and no use of the user's input log as data (charter privacy veto)
- Task Verifies use `CHECK_PRIVACY_SCOPE=generated`; the strict privacy tree check runs in the project Verify against a tree that tracks `.project/` (LESSONS 001, 006)
- A task that renames or deletes files greps every test, script, allowlist and template for the old paths and names at plan time and includes them in its files (LESSONS 005); renamed files need `git add -N` before Nix builds see them
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; bound branch gsd-path/M009

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace (`crates/{engine,eval,fcitx5,input,log,mitsume,rule}`) plus the fcitx5 C++ addon via the Nix flake (x86_64-linux). Since M008 the IME converts with the embedded Mitsume (`fluentim_mitsume::ImeJudge`, thresholds 1.0 / 3.0); sweet-engine reaches fluentim only through `use sweet_engine::paths` in `crates/fcitx5/src/lib.rs:55` (`data_dir`, `config_file`, `modified`). The settings crate is `sweet-fcitx5` (`libsweet_fcitx5.a`), the C ABI is `sweet_*` with header `cpp/sweet_ime.h`, the harness reads `SWEET_TEST_DBUS_CONFIG`, `Converter::Sweet` (2.7 / 1.39) sets the eval's M006 adapter defaults. `check-provenance.sh` requires the sweet-ime root import, "Sweet IME contributors" in LICENSE and `sweet-ime` in README; the package installs nine notices, only `sweet-ime.txt` sweet-derived. Moving `paths` into `fluentim-log` or the fcitx5/input/rule source dirs trips `check-privacy.sh` as written. M008's project Verify passed on an identical product tree (772fef4).
- **Must not break**: IME typing behaviour and the D-Bus harness; `config.txt` and input log locations; evaluation reproducibility (`m008-mitsume-reduced.txt` `--compare`, the dev sweep, `--default-check`); privacy, provenance and Nix output checks; the M008 removed-key warnings.
- **Doc-vs-code rulings**: DOCS-AUDIT #1, #2 fix-code (delete the two `eval/*.tsv` in M009; re-confirmed "M009 で 2 つのファイルを消す (推奨)"), planned no; #3, #6 accept-drift; #9, #10, #11 done (M008 T012); #12–#22 fix-doc "比べる手順は消し、11 件は fix-doc で M009 に含める (推奨)", planned no.
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- The SC1 grep pattern collides with history text, pipeline files and committed evaluation reports; exclusions must stay exactly as the charter states (including `':!eval/baseline'` from the 2026-12-17 correction)
- Renaming the C ABI and library breaks the addon load silently if the CMake and C++ sides miss a symbol
- Gate scripts are edited in the same milestone they verify; the strict privacy check must run against a tree that tracks `.project/` (LESSONS.md)
- Deleting `crates/engine` is the first time the workspace builds without it: `check-privacy-test.sh` writes fixtures into `crates/engine/src/`, `privacy-tsv-allowlist.tsv` has rows for it, `fst`/`memmap2` become unused
- Renaming the settings crate changes the eval's dependency; any `args:` or report line that prints a crate or type name would break byte identity (SC2)

## Open questions

- None

## Corrections

- C1 2026-12-17: owner ruling at M009 define, the selected option verbatim: "### sweet-ime を履歴の節にする (推奨) — 「出典とライセンス」の下にある今の `### sweet-ime` 節を履歴の節とし、冒頭 7 行目の sweet-ime の一文はその節へ移します。冒頭には「出典は下を見てください」だけを残します。見出しを変えずに grep の当たりをその節に集められます。"
- C2 2026-12-17: owner ruling at M009 define, the selected option verbatim: "すべて改名する (推奨) — SC1 の文のとおり、grep に当たらない名前も fluentim の名前にします。Converter::Sweet は値の 2.7 / 1.39 をそのまま保ち、評価の出力は変えません。"
- C3 2026-12-17: owner ruling at M009 define, the selected option verbatim: "報告は残し、除外を足す (推奨) — eval/baseline/ の報告は書き換えず、charter の SC1 の除外に `eval/baseline/` を足す直しを申し出ます（roadmap の直しの手順で行います）。コードの言い方と 2 つの tsv の先頭コメントは直します。" (charter correction and roadmap re-slice approved, 3661759)
- C4 2026-12-17: owner ruling at M009 define, the selected option verbatim: "YuSabo90002 — GitHub のアカウント名で Copyright (c) 2026 YuSabo90002 とします。"
- C5 2026-12-17: owner ruling at M009 define, the selected option verbatim: "新しい crate（fluentim-paths）を作る — 置き場所の機能を専用の crate にします。crate が 1 つ増え、check-privacy の許可も足す必要があります。"
- C6 2026-12-17: owner ruling at M009 define, the selected option verbatim: "この案で進める (推奨) — すでにある fluentim-* と FLUENTIM_* の命名にそろいます。細かい名前は計画でこの規則どおりに決めます。"
- C7 2026-12-17: owner ruling at M009 define, the selected option verbatim: "今のまま警告する (推奨) — あなたの config.txt に残っていても警告 1 行で動き続けます。テストの値もそのままで、動きも変えません。"
- C8 2026-12-17: owner ruling at M009 define, the selected option verbatim: "比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。"
- C9 2026-12-17: owner ruling at M009 define, the selected option verbatim: "測り直さず M008 の記録を使う (推奨) — 待ち時間以外の出力が M008 とバイト単位で同じことを示します（縮小版の比較、掃き出しの再現、result hash）。p95 は M008 の T009 の記録を `--default-check` で読むだけにします。静かな PC での測定は要りません。「測り直しは最小限で」に合います。"
- C10 2026-12-17: owner ruling at M009 define, the selected option verbatim: "M009 で 2 つのファイルを消す (推奨) — 以前の判断（#1・#2）どおり消します。もう読むコードがなく、grep の当たりも消えます。README と docs の「入れているのは標本だけ」はそのまま正しくなります。先頭コメントの直しは要らなくなります。" (supersedes the "2 つの tsv の先頭コメントは直します" part of the earlier ruling: the files are deleted instead)
- C11 2026-12-17: owner ruling at M009 define, the selected option verbatim: "決まった grep で確かめる (推奨) — SC1 と同じ範囲（除外も同じ）で `git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET'` が何も出さないこと、`crates/engine` がないこと、Cargo のメンバーと Nix の属性に sweet がないことを確かめます。"
- C12 2026-12-17: owner ruling at M009 define, the selected option verbatim: "置き場所は変えず、使っていない機能は消す (推奨) — config.txt と入力ログの場所（~/.config/fluentim、~/.local/state/fluentim など）は 1 文字も変えません。テストでも確かめます。もう使われていない romaji.tsv の読み書きと zenz_file は移さずに消します。"
