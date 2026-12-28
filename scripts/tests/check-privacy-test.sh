#!/usr/bin/env bash
# scripts/check-privacy.sh が違反を見落とさないことの確認。
#
# リポジトリの外（mktemp -d）に、いまの作業ツリーの追跡ファイルと、未追跡で無視されていない
# ファイル（git ls-files --cached --others --exclude-standard。未コミットの台本も写る）を写し、
# git init・git add -A・git commit した写しを作る。写しごとに違反を 1 つ入れてコミットし、
# scripts/check-privacy.sh（既定の厳しい形）を走らせて、落ちるべきものは非 0 で該当の検査の
# NG を出すこと、手を加えない写しとコメントの行にだけ語を足した写しは 0 になることを確かめる。
# パイプラインの検証台帳 .project/build/verify-ledger.jsonl だけは追跡してよく（0 になる）、
# ほかの .project/ の下・data/ の下の *.jsonl、台帳と同じ名前の *.log、別の場所の同じ名前の台帳は
# NG index: で落ちることも確かめる。アーカイブに移った台帳 .project/archive/NNN-slug/build/verify-ledger.jsonl
# （NNN は数字 3 桁、slug は小文字・数字・-）も 1 本でも複数でも 0 になり、桁数・大文字・深さ・名前・拡張子・
# 前置きの違うパスは、許される台帳をすべて追跡したうえで NG index: とそのパスを出して落ちることも確かめる。
# 写しは終わったら trap で必ず消す。fluentim の作業ツリーそのものは変えない。
#
# devShell の中で、リポジトリのルートから実行する:
#   nix develop -c bash scripts/tests/check-privacy-test.sh
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
unset CHECK_PRIVACY_ONLY CHECK_PRIVACY_SCOPE CHECK_PRIVACY_ALLOWLIST

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-check-privacy-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

g() { git -c user.name=check-privacy-test -c user.email=check-privacy-test@invalid -c commit.gpgsign=false -c core.hooksPath=/dev/null "$@"; }

# 手を加えない写し。
BASE="$WORK/base"
mkdir -p "$BASE"
while IFS= read -r -d '' path; do
  [ -e "$REPO/$path" ] || continue # 作業ツリーで消したファイル
  mkdir -p "$BASE/$(dirname "$path")"
  cp -P "$REPO/$path" "$BASE/$path"
done < <(git -C "$REPO" ls-files -z --cached --others --exclude-standard)
# devShell が張る Mitsume の vendor へのリンク（.cargo/config.toml が git の依存をここへ差し替える）も
# 写す。これがないと写しで cargo tree・cargo metadata --offline が落ちる。target/ は無視されるので
# 写しの git status には出ない。
if [ -L "$REPO/target/nix-mitsume" ]; then
  mkdir -p "$BASE/target"
  cp -P "$REPO/target/nix-mitsume" "$BASE/target/nix-mitsume"
fi
g -C "$BASE" init -q
g -C "$BASE" add -A
g -C "$BASE" commit -q -m 'check-privacy-test: copy of the working tree'

n=0
# 写しごとに独立なので並べて走らせる（1 件が数百 MB 使うので、多くても 8 件まで）。結果は $WORK/out.<番号> に
# 書き、最後に順に出す。結果に ok の行がない件（途中で死んだ件を含む）は失敗と数える。
JOBS="$(( $(nproc) / 2 ))"
[ "$JOBS" -ge 1 ] || JOBS=1
[ "$JOBS" -le 8 ] || JOBS=8
spawn() {
  while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n || true; done
  "$@" > "$WORK/out.$n" 2>&1 &
}

# run_case <名前> <期待: pass | fail> <fail のとき出るはずの NG の接頭辞（例 "NG index:"）> <違反を入れる関数>
run_case() {
  n=$((n + 1))
  spawn do_case "$n" "$@"
}
do_case() {
  local id="$1" name="$2" expect="$3" marker="$4" mutate="$5"
  local copy="$WORK/case$id"
  cp -a "$BASE" "$copy"
  (cd "$copy" && "$mutate")
  g -C "$copy" add -A
  g -C "$copy" commit -q --allow-empty -m "check-privacy-test: $name"
  local out rc=0
  out="$(cd "$copy" && bash scripts/check-privacy.sh 2>&1)" || rc=$?
  if [ "$expect" = pass ]; then
    if [ "$rc" -eq 0 ]; then
      printf 'check-privacy-test: ok   %s（exit 0）\n' "$name"
    else
      printf 'check-privacy-test: FAIL %s（exit 0 のはずが %d）\n%s\n' "$name" "$rc" "$out" >&2
    fi
  else
    if [ "$rc" -ne 0 ] && grep -qF "check-privacy: $marker" <<< "$out"; then
      printf 'check-privacy-test: ok   %s（exit %d、%s）\n' "$name" "$rc" "$marker"
    else
      printf 'check-privacy-test: FAIL %s（非 0 と「%s」のはずが exit %d）\n%s\n' "$name" "$marker" "$rc" "$out" >&2
    fi
  fi
  rm -rf "$copy"
}

untouched() { :; }
add_dict() { mkdir -p assets && printf 'dummy\n' > assets/system.dict; }
add_unnamed_tsv() { printf 'よみ\t表記\n' > crates/input/src/unnamed.tsv; }
add_tcpstream() { printf '\nfn _leak() { let _ = std::mem::size_of::<TcpStream>(); }\n' >> crates/input/src/lib.rs; }
add_zenz_reranker() { printf '\nfn _rerank(_: Option<&ZenzReranker>) {}\n' >> crates/fcitx5/src/lib.rs; }
# 判別の経路に補正と、打った語を覚える口を足す。
add_correct_with_gain() { printf '\nfn _fix(w: &str) -> String { correct_with_gain(w) }\n' >> crates/input/src/lib.rs; }
add_note_typed_word() { printf '\nfn _learn(w: &str) { note_typed_word(w); }\n' >> crates/input/src/lib.rs; }
add_fs_write() { printf '\nfn _save(t: &str) { let _ = std::fs::write("typed.txt", t); }\n' >> crates/fcitx5/src/lib.rs; }
add_file_create() { printf '\nfn _save() { let _ = std::fs::File::create("typed.txt"); }\n' >> crates/input/src/lib.rs; }
add_open_options() { printf '\nfn _save() { let _ = std::fs::OpenOptions::new().append(true).open("typed.txt"); }\n' >> crates/rule/src/lib.rs; }
add_fopen_cpp() {
  local f
  f="$(git ls-files 'crates/fcitx5/cpp/*.cpp' | head -n 1)"
  [ -n "$f" ] || { echo 'check-privacy-test: crates/fcitx5/cpp に .cpp がありません' >&2; exit 1; }
  printf '\nstatic void fluentimSave() { (void)fopen("typed.txt", "w"); }\n' >> "$f"
}
# 窓を作る API の 1 行を足す。$1 は API の名前、$2 は足すソースの種類（rs | cpp）。
window_api_line() {
  local api="$1" kind="$2" f
  if [ "$kind" = cpp ]; then
    f="$(git ls-files 'crates/fcitx5/cpp/*.cpp' | head -n 1)"
    [ -n "$f" ] || { echo 'check-privacy-test: crates/fcitx5/cpp に .cpp がありません' >&2; exit 1; }
    printf '\nstatic void *fluentimWindow() { return (void *)&%s; }\n' "$api" >> "$f"
  else
    printf '\nfn _window() { let _ = %s; }\n' "$api" >> crates/input/src/lib.rs
  fi
}
add_gtk_window_new() { window_api_line gtk_window_new cpp; }
add_gtk_window() { window_api_line GtkWindow cpp; }
add_qwidget() { window_api_line QWidget cpp; }
add_qwindow() { window_api_line QWindow cpp; }
add_qmainwindow() { window_api_line QMainWindow cpp; }
add_wl_surface() { window_api_line wl_compositor_create_surface rs; }
add_xdg_surface() { window_api_line xdg_surface_get_toplevel cpp; }
add_layer_shell() { window_api_line zwlr_layer_shell_v1_get_layer_surface rs; }
add_xcb_window() { window_api_line xcb_create_window cpp; }
add_xcreatewindow() { window_api_line XCreateWindow cpp; }
add_xcreatesimplewindow() { window_api_line XCreateSimpleWindow rs; }
cpp_append() {
  local f
  f="$(git ls-files 'crates/fcitx5/cpp/*.cpp' | head -n 1)"
  [ -n "$f" ] || { echo 'check-privacy-test: crates/fcitx5/cpp に .cpp がありません' >&2; exit 1; }
  printf '\n%s\n' "$1" >> "$f"
}
add_display_only_list() { cpp_append 'static auto fluentimList() { return std::make_unique<fcitx::DisplayOnlyCandidateList>(); }'; }
add_candidate_list_class() { cpp_append 'class FluentimList : public fcitx::CandidateList {};'; }
add_user_interface_class() { cpp_append 'class FluentimPanel final : public fcitx::UserInterface {};'; }
# 入力ログの書き込みは crates/log/src/writer.rs だけ、環境変数は
# crates/log/src/paths.rs の XDG_STATE_HOME・HOME だけ、製品のコードはログを読み戻さず書き先を選ばない。
add_log_open_options() { printf '\nfn _save() { let _ = std::fs::OpenOptions::new().append(true).open("typed.jsonl"); }\n' >> crates/log/src/lib.rs; }
add_log_env_tmpdir() { printf '\nfn _tmp() -> Option<String> { std::env::var("TMPDIR").ok() }\n' >> crates/log/src/writer.rs; }
add_core_fs_write() { printf '\nfn _save(t: &str) { let _ = std::fs::write("typed.txt", t); }\n' >> crates/core/src/session.rs; }
add_core_parse_line() { printf '\nfn _replay(l: &str) { let _ = fluentim_log::parse_line(l); }\n' >> crates/core/src/logging.rs; }
# Windows の文字入力サービス（crates/tsf）: ファイルを書かない、通信しない、ログを読み戻さない、
# ビルドの Command::new は許可の 1 箇所だけ。
add_tsf_create_file() { printf '\nfn _save() { let _ = unsafe { CreateFileW(None, 0, None, None, 0, 0, None) }; }\n' >> crates/tsf/src/text.rs; }
add_tsf_winhttp() { printf '\nfn _get() { let _ = unsafe { WinHttpOpen(None, 0, None, None, 0) }; }\n' >> crates/tsf/src/keys.rs; }
add_tsf_networking_feature() { sed -i 's/    "Win32_Foundation",/    "Win32_Foundation",\n    "Win32_Networking_WinSock",/' crates/tsf/Cargo.toml; }
add_tsf_parse_line() { printf '\nfn _replay(l: &str) { let _ = fluentim_log::parse_line(l); }\n' >> crates/tsf/src/text.rs; }
add_tsf_build_command() { printf '\nfn _again() { let _ = Command::new("llvm-rc"); }\n' >> crates/tsf/build.rs; }
add_fcitx5_parse_line() { printf '\nfn _replay(l: &str) { let _ = fluentim_log::parse_line(l); }\n' >> crates/fcitx5/src/lib.rs; }
add_input_writer_at() { printf '\nfn _elsewhere() { let _ = fluentim_log::Writer::at(std::path::PathBuf::from("/tmp")); }\n' >> crates/input/src/lib.rs; }
add_input_log_dep() {
  awk '{ print } /^\[dependencies\]$/ { print "fluentim-log = { path = \"../log\" }" }' crates/input/Cargo.toml > crates/input/Cargo.toml.new
  mv crates/input/Cargo.toml.new crates/input/Cargo.toml
  grep -qF 'fluentim-log' crates/input/Cargo.toml || { echo 'check-privacy-test: crates/input/Cargo.toml に [dependencies] がありません' >&2; exit 1; }
}
add_comment_log_words() {
  printf '\n// fluentim_log::parse_line も Writer::at( も serde_json::from_str も使わない\n' >> crates/fcitx5/src/lib.rs
  printf '\n// OpenOptions と std::env::var("TMPDIR") はここでは使わない\n' >> crates/log/src/lib.rs
  printf '\n# fluentim-log には依存しない\n' >> crates/input/Cargo.toml
}
add_tsf_create_process() { printf '\nfn _run() { let _ = unsafe { CreateProcessW(None, None, None, None, false, Default::default(), None, None, &x, &mut y) }; }\n' >> crates/tsf/src/text.rs; }
# 設定アプリ（settings/）: 書くのは file.rs だけ、通信しない、外から操作する機能は無効。
add_settings_fs_write() { printf '\nfn _save(t: &str) { let _ = std::fs::write("typed.txt", t); }\n' >> settings/src/view.rs; }
add_settings_tcp() { printf '\nfn _leak() { let _ = std::net::TcpStream::connect("example.invalid:80"); }\n' >> settings/src/store.rs; }
add_settings_command() { printf '\nfn _run() { let _ = std::process::Command::new("sh"); }\n' >> settings/src/file.rs; }
add_settings_url() { printf '\nfn _open(cx: &gpui_kit::App) { cx.open_url("https://example.invalid/?typed"); }\n' >> settings/src/view.rs; }
# lock まで更新する（しないと、機能の検査の前に lock の不一致で落ちる）。inspector は取得を増やさない。
enable_settings_inspector() {
  sed -i 's/^gpui-kit = "=1.2.0"$/gpui-kit = { version = "=1.2.0", features = ["inspector"] }/' settings/Cargo.toml
  (cd settings && cargo tree --offline -e normal --target x86_64-unknown-linux-gnu > /dev/null 2>&1)
}
settings_allowlist_drop_row() { sed -i '$d' scripts/privacy-settings-allowlist.tsv; }
settings_allowlist_wildcard() { printf 'lib\tzbus\t6.9.0\tsrc/*.rs\tsocket\t1\t理由\n' >> scripts/privacy-settings-allowlist.tsv; }
add_comment_simeji() { printf '\n// simeji は外した（curl も TcpStream も使わない）\n' >> crates/input/src/lib.rs; }
restore_simeji() { mkdir -p crates/engine/src && printf 'pub fn simeji_candidates() {}\n' > crates/engine/src/simeji.rs; }
# M009 で消した crates/engine/ の 1 ファイルを戻す。
restore_engine() { mkdir -p crates/engine && printf '[package]\nname = "engine"\n' > crates/engine/Cargo.toml; }
# 置き場所のクレート fluentim-paths は読むだけ: 書き込みの API と、XDG_CONFIG_HOME・XDG_DATA_HOME・HOME の
# ほかの環境変数を読む行を足す。
add_paths_fs_write() { printf '\nfn _save(p: &std::path::Path) { let _ = std::fs::write(p, "x"); }\n' >> crates/paths/src/lib.rs; }
add_paths_env_other() { printf '\nfn _tmp() -> Option<std::ffi::OsString> { std::env::var_os("TMPDIR") }\n' >> crates/paths/src/lib.rs; }
allowlist_add_row() {
  printf 'lib\tlibc\t0.2.191\tsrc/unix/mod.rs\tsocket\t1\t足した行（実測にない）\n' >> scripts/privacy-allowlist.tsv
}
allowlist_change_count() {
  local first
  first="$(grep -vnE '^(#|[[:space:]]*$)' scripts/privacy-allowlist.tsv | head -n 1 | cut -d: -f1)"
  [ -n "$first" ] || { echo 'check-privacy-test: 許可リストに行がありません' >&2; exit 1; }
  awk -F '\t' -v OFS='\t' -v line="$first" 'NR == line { $6 = $6 + 1 } { print }' \
    scripts/privacy-allowlist.tsv > scripts/privacy-allowlist.tsv.new
  mv scripts/privacy-allowlist.tsv.new scripts/privacy-allowlist.tsv
}
allowlist_wildcard() {
  printf 'lib\tlibc\t0.2.191\t*\texec_cmd\t1\tcrate 全体を許す（書けないはず）\n' >> scripts/privacy-allowlist.tsv
}
allowlist_directory() {
  printf 'lib\tlibc\t0.2.191\tsrc/\tsocket\t1\tディレクトリを許す（書けないはず）\n' >> scripts/privacy-allowlist.tsv
}
allowlist_no_reason() {
  printf 'lib\tlibc\t0.2.191\tsrc/lib.rs\tsocket\t1\t \n' >> scripts/privacy-allowlist.tsv
}
tsv_allowlist_wildcard() {
  printf 'crates/*.tsv\tすべての tsv を許す（書けないはず）\n' >> scripts/privacy-tsv-allowlist.tsv
  printf 'よみ\t表記\n' > crates/input/src/unnamed.tsv
}
# パイプラインの検証台帳（ないときは 1 行の JSON で作る）と、許されないほかの *.jsonl・*.log。
track_ledger() {
  mkdir -p .project/build
  [ -f .project/build/verify-ledger.jsonl ] || printf '{"task":"check-privacy-test"}\n' > .project/build/verify-ledger.jsonl
  g add -f .project/build/verify-ledger.jsonl
}
add_project_jsonl() { track_ledger; printf '{}\n' > .project/other.jsonl; }
add_project_build_jsonl() { track_ledger; printf '{}\n' > .project/build/other.jsonl; }
add_data_jsonl() { track_ledger; mkdir -p data && printf '{}\n' > data/x.jsonl; }
add_ledger_log() { track_ledger; printf 'log\n' > .project/build/verify-ledger.log; }
add_nested_ledger() { track_ledger; mkdir -p nested/.project/build && printf '{}\n' > nested/.project/build/verify-ledger.jsonl; }
# 1 つのファイルを（なければ 1 行の JSON で作って）追跡する。$1 はリポジトリのルートからの相対パス。
# アーカイブに移った台帳は出荷ごとに 1 本ずつ増える。
track_file() {
  mkdir -p "$(dirname "$1")"
  [ -f "$1" ] || printf '{"task":"check-privacy-test"}\n' > "$1"
  g add -f -- "$1"
}
track_archived_ledger() { track_ledger; track_file .project/archive/001-x/build/verify-ledger.jsonl; }
track_two_archived_ledgers() { track_archived_ledger; track_file .project/archive/002-y-z/build/verify-ledger.jsonl; }

# run_index_path_case <パス>: 許される台帳（いまの 1 本とアーカイブの 2 本）を追跡し、<パス> を 1 つ足して
# 追跡すると、非 0 で「NG index:」を出し、その一覧の行に <パス> が出ることを確かめる。
run_index_path_case() {
  n=$((n + 1))
  spawn do_index_path_case "$n" "$1"
}
do_index_path_case() {
  local id="$1" extra="$2"
  local copy="$WORK/case$id" name="$extra を追跡に足す"
  cp -a "$BASE" "$copy"
  (cd "$copy" && track_two_archived_ledgers && track_file "$extra")
  g -C "$copy" add -A
  g -C "$copy" commit -q --allow-empty -m "check-privacy-test: $name"
  local out rc=0
  out="$(cd "$copy" && bash scripts/check-privacy.sh 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] && grep -qF 'check-privacy: NG index:' <<< "$out" && grep -qxF "  $extra" <<< "$out"; then
    printf 'check-privacy-test: ok   %s（exit %d、NG index: と %s）\n' "$name" "$rc" "$extra"
  else
    printf 'check-privacy-test: FAIL %s（非 0 と「NG index:」と「%s」の行のはずが exit %d）\n%s\n' "$name" "$extra" "$rc" "$out" >&2
  fi
  rm -rf "$copy"
}

run_case '手を加えない写し' pass '' untouched
run_case 'コメントの行にだけ simeji を足す' pass '' add_comment_simeji
run_case 'コメントの行にだけ入力ログの語を足す' pass '' add_comment_log_words
run_case 'crates/log/src/lib.rs に OpenOptions の行を足す' fail 'NG code: crates/log/src の crates/log/src/writer.rs の外に' add_log_open_options
run_case 'crates/log/src/writer.rs で env::var("TMPDIR") を読む' fail 'NG code: crates/log/src で環境変数を読む所' add_log_env_tmpdir
run_case 'crates/fcitx5/src に fluentim_log::parse_line の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートにログの読み戻し' add_fcitx5_parse_line
run_case 'crates/input/src に Writer::at( の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートにログの読み戻し' add_input_writer_at
run_case 'crates/input/Cargo.toml に fluentim-log の依存を足す' fail 'NG code: crates/input・crates/rule が fluentim-log に依存' add_input_log_dep
run_case '*.dict のファイルを追跡に足す' fail 'NG index:' add_dict
run_case '名指しにない *.tsv を足す' fail 'NG index:' add_unnamed_tsv
run_case 'crates/input/src に TcpStream の行を足す' fail 'NG code:' add_tcpstream
run_case 'crates/fcitx5/src に ZenzReranker の行を足す' fail 'NG code:' add_zenz_reranker
run_case 'crates/engine/src/simeji.rs を戻す' fail 'NG index:' restore_simeji
run_case 'crates/engine/Cargo.toml を戻す' fail 'NG index: 範囲外のクレート' restore_engine
run_case 'crates/paths/src に fs::write の行を足す' fail 'NG code: crates/paths/src にファイルやディレクトリを作る' add_paths_fs_write
run_case 'crates/paths/src で env::var_os("TMPDIR") を読む' fail 'NG code: crates/paths/src で環境変数を読む所' add_paths_env_other
run_case 'crates/input/src に correct_with_gain の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートに禁止の部分' add_correct_with_gain
run_case 'crates/input/src に note_typed_word の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートに禁止の部分' add_note_typed_word
run_case 'crates/fcitx5/src に fs::write の行を足す' fail 'NG code:' add_fs_write
run_case 'crates/core/src に fs::write の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートに禁止の部分' add_core_fs_write
run_case 'crates/tsf/src に CreateFileW の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートに禁止の部分' add_tsf_create_file
run_case 'crates/tsf/src に WinHttpOpen の行を足す' fail 'NG code: crates/ のソースか Cargo.toml に Windows の通信' add_tsf_winhttp
run_case 'crates/tsf/Cargo.toml に Win32_Networking_WinSock を足す' fail 'NG code: crates/ のソースか Cargo.toml に Windows の通信' add_tsf_networking_feature
run_case 'crates/tsf/src に fluentim_log::parse_line の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートにログの読み戻し' add_tsf_parse_line
run_case 'crates/tsf/build.rs に 2 つ目の Command::new を足す' fail 'NG code: crates/ のソースの Command::new が許可と一致しません' add_tsf_build_command
run_case 'crates/core/src に fluentim_log::parse_line の行を足す' fail 'NG code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートにログの読み戻し' add_core_parse_line
run_case 'crates/input/src に File::create の行を足す' fail 'NG code:' add_file_create
run_case 'crates/rule/src に OpenOptions の行を足す' fail 'NG code:' add_open_options
run_case 'crates/fcitx5/cpp に fopen の行を足す' fail 'NG code:' add_fopen_cpp
run_case 'crates/fcitx5/cpp に gtk_window_new の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_gtk_window_new
run_case 'crates/fcitx5/cpp に GtkWindow の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_gtk_window
run_case 'crates/fcitx5/cpp に QWidget の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_qwidget
run_case 'crates/fcitx5/cpp に QWindow の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_qwindow
run_case 'crates/fcitx5/cpp に QMainWindow の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_qmainwindow
run_case 'crates/input/src に wl_compositor_create_surface の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_wl_surface
run_case 'crates/fcitx5/cpp に xdg_surface の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_xdg_surface
run_case 'crates/input/src に zwlr_layer_shell の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_layer_shell
run_case 'crates/fcitx5/cpp に xcb_create_window の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_xcb_window
run_case 'crates/fcitx5/cpp に XCreateWindow の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_xcreatewindow
run_case 'crates/input/src に XCreateSimpleWindow の行を足す' fail 'NG code: crates/ のソースに窓を作る API' add_xcreatesimplewindow
run_case 'crates/fcitx5/cpp に DisplayOnlyCandidateList の行を足す' fail 'NG code: crates/fcitx5/cpp に CommonCandidateList 以外' add_display_only_list
run_case 'crates/fcitx5/cpp に fcitx::CandidateList を継承する class を足す' fail 'NG code: crates/fcitx5/cpp に CommonCandidateList 以外' add_candidate_list_class
run_case 'crates/fcitx5/cpp に fcitx::UserInterface を継承する class を足す' fail 'NG code: crates/fcitx5/cpp に CommonCandidateList 以外' add_user_interface_class
run_case 'crates/tsf/src に別の CreateProcessW を足す' fail 'NG code: プロセスを起こす Windows の API' add_tsf_create_process
run_case 'settings/src/view.rs に fs::write の行を足す' fail 'NG settings: settings/src/file.rs の外に' add_settings_fs_write
run_case 'settings/src に TcpStream の行を足す' fail 'NG settings: settings/ のソースか Cargo.toml に通信' add_settings_tcp
run_case 'settings/src/file.rs に Command::new の行を足す' fail 'NG settings: settings/ のソースか Cargo.toml に通信' add_settings_command
run_case 'settings/src に別の URL を開く行を足す' fail 'NG settings: settings/ のソースか Cargo.toml に通信' add_settings_url
run_case 'gpui-kit の開発用の機能を有効にする' fail 'NG settings: 外から操作する機能か開発用の機能が有効です' enable_settings_inspector
run_case '設定アプリの許可リストから 1 行消す' fail 'NG settings: 依存のソースの箇所' settings_allowlist_drop_row
run_case '設定アプリの許可リストに * の行を足す' fail 'NG settings: 許可リスト' settings_allowlist_wildcard
run_case '許可リストに 1 行足す' fail 'NG deps: 依存のソース' allowlist_add_row
run_case '許可リストの箇所数を変える' fail 'NG deps: 依存のソース' allowlist_change_count
run_case '許可リストに * の行を足す' fail 'NG deps: 許可リスト' allowlist_wildcard
run_case '許可リストにディレクトリの行を足す' fail 'NG deps: 許可リスト' allowlist_directory
run_case '許可リストに理由の空の行を足す' fail 'NG deps: 許可リスト' allowlist_no_reason
run_case 'tsv の許可リストに * の行を足す' fail 'NG index: 許可リスト' tsv_allowlist_wildcard
run_case '.project/build/verify-ledger.jsonl を追跡する' pass '' track_ledger
run_case '.project/other.jsonl を追跡に足す' fail 'NG index:' add_project_jsonl
run_case '.project/build/other.jsonl を追跡に足す' fail 'NG index:' add_project_build_jsonl
run_case 'data/x.jsonl を追跡に足す' fail 'NG index:' add_data_jsonl
run_case '.project/build/verify-ledger.log を追跡に足す' fail 'NG index:' add_ledger_log
run_case 'nested/.project/build/verify-ledger.jsonl を追跡に足す' fail 'NG index:' add_nested_ledger
run_case '.project/archive/001-x/build/verify-ledger.jsonl を追跡する' pass '' track_archived_ledger
run_case 'アーカイブの台帳 001-x と 002-y-z を追跡する' pass '' track_two_archived_ledgers
run_index_path_case .project/archive/01-x/build/verify-ledger.jsonl
run_index_path_case .project/archive/0001-x/build/verify-ledger.jsonl
run_index_path_case .project/archive/001-X/build/verify-ledger.jsonl
run_index_path_case .project/archive/001-x/sub/build/verify-ledger.jsonl
run_index_path_case .project/archive/001-x/build/other.jsonl
run_index_path_case .project/archive/001-x/build/verify-ledger.log
run_index_path_case .project/archive/build/verify-ledger.jsonl
run_index_path_case nested/.project/archive/001-x/build/verify-ledger.jsonl

wait
failures=0
for ((i = 1; i <= n; i++)); do
  cat "$WORK/out.$i"
  grep -q '^check-privacy-test: ok  ' "$WORK/out.$i" || failures=$((failures + 1))
done
if [ "$failures" -ne 0 ]; then
  printf 'check-privacy-test: %d / %d 件が期待と違いました\n' "$failures" "$n" >&2
  exit 1
fi
printf 'check-privacy-test: %d 件すべて期待どおり\n' "$n"
