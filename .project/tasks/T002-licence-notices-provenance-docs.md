---
id: T002
title: LICENSE を fluentim 自身の MIT（Copyright (c) 2026 YuSabo90002）にし、入れる sweet-ime.txt を外し、出所と Nix の出力の検査を書き直し、README の履歴の節に上流の表示を集め、README・docs・.github のひな形を直して、SC1 の grep が履歴の節の外で何も出さないことを確かめる
wave: 2
deps: [T001]
status: done
agent: build_T002
base: e049ad245ec2c923edab9c5222003f66aa544da3
worktree: null
task_branch: null
files:
  - LICENSE
  - nix/package.nix
  - scripts/check-nix-output.sh
  - scripts/check-provenance.sh
  - README.md
  - docs/evaluation.md
  - docs/walkthrough.md
  - docs/m008-mitsume.md
  - docs/m006-mitsume.md
  - .github/ISSUE_TEMPLATE/in_app_conversion_report.md
  - .github/PULL_REQUEST_TEMPLATE/japanese.md
  - .github/pull_request_template.md
---

# T002 — LICENSE を fluentim 自身の MIT（Copyright (c) 2026 YuSabo90002）にし、入れる sweet-ime.txt を外し、出所と Nix の出力の検査を書き直し、README の履歴の節に上流の表示を集め、README・docs・.github のひな形を直して、SC1 の grep が履歴の節の外で何も出さないことを確かめる

## Context

After T001 no code, crate, symbol, script line or data file outside this task's files names sweet-ime. This task flips the licence and notices and finishes program SC1 (INTENT SC1, SC4; ROADMAP M009 "rewriting LICENSE, check-provenance, check-nix-output and the installed notices in one step"). LICENSE today is the upstream MIT file (`Copyright (c) 2026 Sweet IME contributors`); owner ruling C4: it becomes fluentim's own MIT notice `Copyright (c) 2026 YuSabo90002`. `nix/package.nix:129` installs `../LICENSE` as share/fluentim/licenses/sweet-ime.txt; it is dropped and the other eight notices stay (`mitsume-engine.txt`, `mitsume-v1-nano.txt`, `mitsume-single-kanji.txt`, `mitsume-signs.txt`, `ggml.txt`, `dictionary-oss.txt`, `sudachidict.txt`, `english-words.txt`). `scripts/check-provenance.sh` requires the upstream LICENSE line and the README word `sweet-ime`; `scripts/check-nix-output.sh` requires and exempts `sweet-ime.txt` and lists forbidden names literally. Owner rulings C1/E2: the history section is README's existing `### sweet-ime` subsection under `## 出典とライセンス` (lines 171–177 at HEAD, up to the next heading); README line 7's sentence moves into it and the intro keeps only a pointer to 出典とライセンス; N1: that section keeps the upstream MIT notice (copyright line, source URL, commit). C8: DOCS-AUDIT fix-doc #12–#22 are fixed here and the walkthrough's side-by-side sweet-ime steps (3 and 6) are deleted.

## Approach

- SC1 search space and checks are exactly INTENT SC1 (both charter patterns, exclusions `':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline'`); every hit outside README's history section goes — reword, do not hide: README lines 7, 13 (side-by-side directories), 27, 32, 46 (`sweet-ime.txt` in the installed list), 48; `docs/evaluation.md` (42 lines: "sweet-zenz" records become e.g. "the deleted upstream zenz scorer (M005)"; `sweet_fcitx5::…` becomes `fluentim_fcitx5::…`, `SWEET_*_NATS`/`converter = sweet` defaults become `PREVIOUS_*_NATS` / the previous default; `crates/engine/src/…` slice sources stay described as historical but without a pattern hit if they hit), `docs/walkthrough.md`, `docs/m008-mitsume.md`. Historic statements stay true (they describe records); only names change. Never edit `eval/baseline/` (C3).
- `### sweet-ime` (heading unchanged) keeps the source URL, commit `aff073b69154d25b11965e54181141508e1abb9c` (v0.8.6), `MIT（Copyright (c) 2026 Sweet IME contributors）`, the import-commit note, and receives line 7's sentence; `## 出典とライセンス`'s first line says LICENSE is fluentim's own MIT and the upstream notice is kept in that section. The intro keeps a pointer only (E2).
- LICENSE: the standard MIT text with `MIT License` and `Copyright (c) 2026 YuSabo90002`, no upstream notice. `nix/package.nix`: drop the `sweet-ime.txt` install (and `../LICENSE` from the source fileset if nothing else needs it), `meta.description` without the upstream name; keep every other notice and `meta.license = lib.licenses.mit`; add no new notice file.
- `scripts/check-provenance.sh`: keep check 1 (the only root commit is the pinned import commit `e9c02cab…` with no parent and the pinned upstream tree), check 3 (README names every source and licence) and check 4 (no dictionary or model tracked); check 2 becomes: LICENSE is MIT with `Copyright (c) 2026 YuSabo90002` and does not carry the upstream copyright line; check 3 additionally requires README's history section to carry the upstream source URL, commit and copyright line. The script itself must not hit either charter pattern: derive upstream strings from immutable history (e.g. `Source:` line of the import commit's message, the `Copyright` line of `git show <import>:LICENSE`) or another non-literal form; dropping the sweet-ime-specific literal checks is allowed (N4).
- `scripts/check-nix-output.sh`: the required list loses `sweet-ime.txt` (header comment: eight notices); the exemption goes; the forbidden-name check stays for every installed path with no exemption, expressed without a pattern hit (e.g. the existing `former="sek""kai"` idiom, case-folded) and still covering the same names; a reinstalled `sweet-ime.txt` must now fail it.
- N4 (judgment, prohibition — Must not: "loosen a privacy or provenance rule while rewriting the gate scripts in the same milestone"; Detail: "The reviewer checks `scripts/check-privacy.sh` and `scripts/check-provenance.sh` diffs only rename paths, add the `fluentim-paths` allowance (env reads of `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME`, no file-write API) and drop the sweet-ime-specific checks, with no other rule removed or widened"): in this task the `check-provenance.sh` diff (and, by the same standard, `check-nix-output.sh`) only drops or re-expresses sweet-ime-specific checks and adds the YuSabo90002/history-section checks.
- DOCS-AUDIT fix-doc (`.project/research/DOCS-AUDIT.md` § Remediation queue has each claim and suggested action; do not edit DOCS-AUDIT.md): #12 drop the zenz model line from `.github/ISSUE_TEMPLATE/in_app_conversion_report.md` (or replace it with the Mitsume bundle, which has no setting); #13, #14 PR templates: drop `crates/engine`, `crates/runtime`, `crates/dictc`, add `crates/mitsume` and `crates/paths`; #15 `length-bound holds:` is in zenz and `--adapter ime` reports; #16 latency passes run Mitsume at `--threads` threads (zenz records used the own runtime); #17 `runtime: own` reports are read-only records that `--compare` refuses (exit 1), drop or annotate the `own-x86_64-xsmall-reduced.txt` command; #18 note the `own-x86_64-xsmall-reduced.txt` compare no longer runs after M008 T011; #19 rewrite the T010 IME bullet and the `--threshold-nats` row in the past tense (the IME has no `converter` key since M008 T012); #20 retitle the "Mitsume（評価だけ）" section: Mitsume and `english.dat` are installed in `.#fluentim` since M008; #21 `docs/m006-mitsume.md`: note M008 removed the zenz path, so its compare is a historical result; #22 `docs/m008-mitsume.md`: mark the T005 "default stays `sweet`" statements as the state at T005.
- C8: delete walkthrough steps 3 and 6 (side-by-side sweet-ime snapshot), the `Sweet IME` line of step 5, the `flake.nix` comment about installing sweet-ime alongside, the purpose sentence at line 25 and the result row (`sweet-ime の設定とデータ`), renumber steps and fix in-document references.
- N2 (INTENT): list every user-visible or harness-visible text the milestone changed, with its reason: in `docs/evaluation.md` the reworded refusal line (contract text, "the upstream name left the code, M009"), in `docs/walkthrough.md` the harness section names `FLUENTIM_TEST_DBUS_CONFIG` as the variable (renamed in M009 from the previous name, same use). Docs naming crate, library, header, constants or env var use T001's Interface contract names.

## Interface contract

- Settings crate: package `fluentim-fcitx5` in `crates/fcitx5`, Rust lib `fluentim_fcitx5`, static library `libfluentim_fcitx5.a`, header `crates/fcitx5/cpp/fluentim.h`, C ABI prefix `fluentim_`; re-exported at the crate root as before: `fluentim_fcitx5::{Settings, Converter, converter_thresholds, MITSUME_THRESHOLD_NATS, MITSUME_STRONG_NATS, PREVIOUS_THRESHOLD_NATS, PREVIOUS_STRONG_NATS}`; `pub enum Converter { Previous, Mitsume }` with `Converter::Previous.key() == "previous"`; `pub const PREVIOUS_THRESHOLD_NATS: f64 = 2.7;`, `pub const PREVIOUS_STRONG_NATS: f64 = 1.39;`; MITSUME values unchanged (1.0 / 3.0).
- Test environment variable: `FLUENTIM_TEST_DBUS_CONFIG`, set by the `flake.nix` devShell and read by `crates/fcitx5/tests/run-dbus-harness.sh`; the previous variable is read nowhere.
- Paths crate: package `fluentim-paths` in `crates/paths`, lib `fluentim_paths`, `pub fn config_dir() -> Option<PathBuf>`, `pub fn config_file() -> Option<PathBuf>`, `pub fn data_dir() -> Option<PathBuf>`, `pub fn modified(path: Option<PathBuf>) -> Option<std::time::SystemTime>`; `config.txt` at `$XDG_CONFIG_HOME/fluentim/config.txt` (default ~/.config/fluentim/config.txt), data at `$XDG_DATA_HOME/fluentim` (default ~/.local/share/fluentim), input log at `$XDG_STATE_HOME/fluentim/log` (default ~/.local/state/fluentim/log), pinned by `crates/paths/tests/per_user_paths.rs`.
- Evaluation refusal line for a report without `runtime: own|mitsume`: `the report was recorded with the deleted upstream zenz scorer and cannot be rerun; the zenz path was removed in M008 and the report is a read-only record` (stderr, `fluentim-eval: error:` prefix, exit 1).
- Deleted paths: `crates/engine`, `eval/everyday.tsv`, `eval/newwords.tsv`; workspace members `crates/{fcitx5,rule,input,log,eval,mitsume,paths}`.

## Intent coverage

- SC1
- SC4

## Acceptance criteria

1. (SC1, E1–E4, N1, C1, C11) Over INTENT SC1's search space, `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_'` and `git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET'` print only lines from README's `### sweet-ime` line up to the line before the next heading, and that subsection sits under `## 出典とライセンス` and carries the upstream source URL, commit `aff073b69154d25b11965e54181141508e1abb9c` and `Copyright (c) 2026 Sweet IME contributors`; README's intro no longer names the upstream and points to 出典とライセンス; `crates/engine` does not exist; no `Cargo.lock` package name, `Cargo.toml` line or Nix flake package/app attribute contains `sweet`; `eval/baseline/` is byte-identical to 40de134.
2. (SC4, E10) `nix build .#fluentim` installs exactly the eight notices listed in Context under `share/fluentim/licenses/` and no `sweet-ime.txt`; LICENSE is MIT with the line `Copyright (c) 2026 YuSabo90002` and no upstream notice; `scripts/check-nix-output.sh`, the rewritten `scripts/check-provenance.sh` and `CHECK_PRIVACY_SCOPE=generated` `scripts/check-privacy.sh` print ok.
3. (N4) The `check-provenance.sh` and `check-nix-output.sh` diffs drop or re-express only sweet-ime-specific checks (import commit and tree pins, README sources, no tracked dictionary/model, forbidden installed names all still enforced) and add the LICENSE-owner and history-section checks.
4. (C8, DOCS-AUDIT #12–#22) Each of #12–#22 is fixed as in Approach; walkthrough steps 3 and 6 and their result row are gone and the remaining steps are renumbered.
5. (N2) `docs/evaluation.md` names the reworded refusal line with its reason; `docs/walkthrough.md` names `FLUENTIM_TEST_DBUS_CONFIG`; docs name the settings constants as `fluentim_fcitx5::…` / `PREVIOUS_*`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && ! test -e "$out/share/fluentim/licenses/sweet-ime.txt" && for n in mitsume-engine mitsume-v1-nano mitsume-single-kanji mitsume-signs ggml dictionary-oss sudachidict english-words; do test -s "$out/share/fluentim/licenses/$n.txt" || exit 1; done && test "$(ls "$out/share/fluentim/licenses" | wc -l)" -eq 8 && grep -qx 'MIT License' LICENSE && grep -qx 'Copyright (c) 2026 YuSabo90002' LICENSE && ! grep -qi 'sweet' LICENSE && bash scripts/check-provenance.sh && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && ! test -e crates/engine && git diff --quiet 40de134 -- eval/baseline && s=$(grep -n -x '### sweet-ime' README.md | cut -d: -f1) && test -n "$s" && e=$(awk -v s="$s" 'NR>s && /^#/ {print NR; exit}' README.md) && test -n "$e" && test "$(awk -v s="$s" 'NR<s && /^## /{t=$0} END{print t}' README.md)" = '## 出典とライセンス' && h=$(sed -n "${s},$((e-1))p" README.md) && grep -qF 'Copyright (c) 2026 Sweet IME contributors' <<<"$h" && grep -qF 'aff073b69154d25b11965e54181141508e1abb9c' <<<"$h" && grep -qF 'https://github.com/frost-1256/' <<<"$h" && { git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline' || true; git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline' || true; } | awk -F: -v s="$s" -v e="$e" '!($1=="README.md" && $2>=s && $2<e) {print; n++} END{exit (n>0)}' && ! grep -i -E '^name = ".*sweet' Cargo.lock && ! grep -qi 'sweet' Cargo.toml && pk=$(nix eval --json .#packages.x86_64-linux --apply builtins.attrNames) && ! grep -qi sweet <<<"$pk" && ap=$(nix eval --json .#apps.x86_64-linux --apply builtins.attrNames) && ! grep -qi sweet <<<"$ap" && ! grep -q 'zenz_model' .github/ISSUE_TEMPLATE/in_app_conversion_report.md && ! grep -q -E 'crates/(engine|runtime|dictc)' .github/PULL_REQUEST_TEMPLATE/japanese.md .github/pull_request_template.md && grep -q 'crates/mitsume' .github/PULL_REQUEST_TEMPLATE/japanese.md && grep -q 'crates/mitsume' .github/pull_request_template.md && ! grep -qF 'その経路を消すまでの一時的なもの' docs/evaluation.md && ! grep -qF 'インストールするパッケージには入りません' docs/evaluation.md && grep -qF 'deleted upstream zenz scorer' docs/evaluation.md && grep -qF 'fluentim_fcitx5::MITSUME_THRESHOLD_NATS' docs/evaluation.md && grep -qF 'FLUENTIM_TEST_DBUS_CONFIG' docs/walkthrough.md
```

Heavy: yes

## Log

- 2026-12-17 — created by planner
- 2026-12-17 — build_T002 implementation: LICENSE → MIT `Copyright (c) 2026 YuSabo90002`; nix/package.nix drops the `sweet-ime.txt` install, `../LICENSE` from the source fileset and the upstream name from `meta.description` (eight notices remain, `meta.license` unchanged); scripts/check-provenance.sh keeps checks 1/3/4 (import commit, parent, Source/Commit/Version lines, tree pin, README sources, no tracked dict/model), check 2 now requires the YuSabo90002 MIT LICENSE and rejects the upstream copyright line read from `git show <import>:LICENSE`, check 3 also requires the README history section (`### <upstream>` under `## 出典とライセンス`) to carry source URL, commit and upstream copyright line; the upstream name is split (`"sweet""-ime"`); scripts/check-nix-output.sh drops `sweet-ime.txt` from the required list and the exemption, header says eight notices, forbidden-name check now case-folds every installed path with no exemption (same names incl. SweetIME); README intro keeps only a pointer, line 7 sentence moved into `### sweet-ime`, licence section first line names fluentim's own MIT, side-by-side/sweet-dictc/sweet-ime.txt mentions reworded; docs/walkthrough.md steps 3 and 6, the Sweet IME line, flake comment, purpose sentence and result row removed, steps renumbered (refs 「導入」の 4.→3., 2.〜6.→2.〜4.), FLUENTIM_TEST_DBUS_CONFIG named (N2); docs/evaluation.md: sweet-zenz → 旧採点器, sweet-engine → 上流から引き継いだエンジン, `fluentim_fcitx5::…`/`PREVIOUS_THRESHOLD_NATS`, DOCS-AUDIT #15–#20 fixed, refusal line rewording recorded with reason (N2); docs/m006-mitsume.md #21; docs/m008-mitsume.md #22 plus name rewording and the two tsv lines (now deleted in M009, wave-1 warning); .github templates #12–#14.
- 2026-12-17 — build_T002 cheap checks: both SC1 greps over the SC1 search space print 0 lines outside README lines 171–179 (`### sweet-ime` section, under `## 出典とライセンス`) — pass; `bash scripts/check-provenance.sh` → `check-provenance: ok`; `bash -n` on both edited scripts — ok; LICENSE greps (MIT License, YuSabo90002, no sweet) — ok; .github template greps — ok; docs greps from Verify (no 一時的なもの / インストールするパッケージには入りません, deleted upstream zenz scorer, fluentim_fcitx5::MITSUME_THRESHOLD_NATS, FLUENTIM_TEST_DBUS_CONFIG) — ok; Cargo.lock/Cargo.toml no sweet — ok; crates/engine absent — ok; eval/baseline unchanged vs 40de134 — ok; forbidden-name case logic flags sweet-ime.txt, SweetIME, sweetui — ok. No new files created. Full Verify not run locally per owner ruling 'T002 は手元の検査を省く'; the orchestrator's authoritative Verify is the evidence.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API はない
  check-privacy: ok code: crates/paths/src で環境変数を読むのは XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけ
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
  ```
