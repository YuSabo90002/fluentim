#!/usr/bin/env bash
# fluentim の秘匿検査。
# 打った内容や辞書・モデルが公開リポジトリと外部へ出ないこと、範囲外のクレートと通信の
# 部分が残っていないこと、fcitx5 クレートと状態機械が禁止の部分を参照しないことを確かめる。
#
# devShell の中で、リポジトリのルートから実行する（リポジトリを読むだけで、何も書かない）:
#   nix develop -c bash scripts/check-privacy.sh
#
# 検査（どれかが落ちると非 0）:
#   1. tree — 作業ツリー: `git status --porcelain` が空。
#      CHECK_PRIVACY_SCOPE=generated のときは、`git status --porcelain --untracked-files=all`
#      の項目のうち target/・result・result-*・data/・third_party/ の下のものと
#      *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log に当たるものだけを数える
#      （自分のパッチを未コミットで持つ task Verify 用。既定は厳しい形）。
#   2. index — 追跡ファイル（`git ls-files`）:
#      - *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log がない（辞書もモデルもない。E2）。
#        例外はパイプラインが追跡する検証台帳だけ: いまの台帳 .project/build/verify-ledger.jsonl と、
#        出荷でアーカイブに移った台帳 .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は
#        数字 3 桁、slug は小文字・数字・- の 1 文字以上）。パス全体で、大文字と小文字を区別して当てる
#        （ほかの .project/ の下や別の場所の *.jsonl・深さや名前の違う台帳は落ちる）。
#      - *.tsv は scripts/privacy-tsv-allowlist.tsv に名指しした同梱データと、3 つの許可リスト
#        自身だけ。名指しの行が追跡されていなければ（古い行）それも落ちる。
#      - 範囲外のクレートと通信の部分のパスに追跡ファイルが 0 件: crates/{tsf-shim,macos,
#        android,installer,settings,ui}/・android/・macos/・crates/engine/（M009 で消した）・
#        crates/engine/src/simeji.rs・
#        crates/engine/src/reports.rs・crates/settings/src/update.rs・crates/engine/src/session.rs・
#        crates/engine/src/session/・crates/engine/tests/session.rs・crates/fcitx5/cpp/ui.cpp。
#   3. code — crates/ の Rust・C・C++ のソース（*.rs *.c *.cc *.cpp *.h。データファイルは見ない）:
#      - curl・simeji・std::net・TcpStream・UdpSocket・TcpListener・reqwest・ureq・hyper・isahc・
#        deleteSurroundingText・delete_surrounding_text・surroundingText がない（N1・N2）。
#        Windows の通信の API（WinHttp*・WinINet の Internet*・HttpOpenRequest*・HttpSendRequest*・
#        URLDownloadTo*・WSAStartup・WSASocket*・getaddrinfo・GetAddrInfo*・Win32_Networking_*・
#        Win32_NetworkManagement_*）もない。
#      - Command::new は下の CODE_COMMAND_ALLOW（ファイル・箇所数・理由）の外にない。
#      - Windows でプロセスを起こす API（CreateProcess*・ShellExecute*・WinExec）は、タスクバーのメニューから
#        設定アプリを開く crates/tsf/src/tip/settings.rs の 1 か所だけ。
#      - fcitx5 クレート（crates/fcitx5/src・crates/fcitx5/cpp）、共通の core（crates/core/src）、設定（crates/config/src）、
#        Windows の文字入力サービス（crates/tsf/src）、状態機械（crates/input/src）、
#        規則の共有クレート（crates/rule/src）に ZenzReranker・with_reranker・with_history・
#        with_user_dict・correct_with_gain・note_typed_word・UndoCommit の参照がない（ZenzReranker を持っていた
#        crates/zenz は M005 で消した。再び入らないように調べ続ける）。ファイルへの書き込みの API（fs::write・
#        File::create・OpenOptions・fs::create_dir・fs::create_dir_all・fs::rename・fs::remove_file・
#        fs::copy・fs::hard_link・fs::set_permissions・fopen・ofstream）もない。config.txt を読む
#        部分も含めて、打った内容をディスクに書かない。Windows のファイルの API（CreateFile*・
#        WriteFile*・CopyFile*・MoveFile*・DeleteFile*・CreateDirectory*・SetFileInformationByHandle）
#        も同じクレートに置かない（学習の書き手は crates/log/src/writer.rs だけ）。許可の行は置かない。
#        crates/tsf/src が書くのはレジストリ（登録: crates/tsf/src/setup.rs）だけ。
#      - fluentim 独自の窓がない: crates/ のソースに窓を作る API（gtk_window_new・
#        gtk_application_window_new・GtkWindow・QWidget・QWindow・QMainWindow・QQuickWindow・
#        wl_compositor_create_surface・xdg_surface・xdg_toplevel・zwlr_layer_shell・xcb_create_window・
#        XCreateWindow・XCreateSimpleWindow。語の頭で当て、後ろに続く名前も数える）がない。
#        crates/fcitx5/cpp では、候補は CommonCandidateList だけを通る: DisplayOnlyCandidateList がなく、
#        名前が CandidateList で終わる型（fcitx::CandidateList を含む）か fcitx::UserInterface を
#        継承する class・struct がない（継承の行は 1 行に書かれたものを見る）。許可の行は置かない。
#      - 入力ログ: ログのクレート crates/log/src だけが書いてよく、
#        書き先は $XDG_STATE_HOME（なければ $HOME/.local/state）の下に限る。
#        (a) crates/log/src で、ファイルやディレクトリを作る・書く・権限を変える API（OpenOptions・
#            DirBuilder・File::create・fs::write・fs::create_dir・fs::create_dir_all・
#            fs::set_permissions・fs::rename・fs::remove_file・fs::copy・fs::hard_link）が
#            crates/log/src/writer.rs の外にない。
#        (b) crates/log/src で環境変数を読む（env::var・env::var_os・env::vars・env::vars_os）のは
#            crates/log/src/paths.rs だけで、`env::var("XDG_STATE_HOME")`・`env::var_os("HOME")` の
#            ように名前を文字列で書いた XDG_STATE_HOME と HOME だけ。
#        (c) fcitx5 クレート・共通の core・状態機械・規則のクレート（crates/fcitx5/src・crates/fcitx5/cpp・
#            crates/core/src・crates/config/src・crates/input/src・crates/rule/src）に、ログの読み戻しの口（parse_line）、書き先を
#            選べる口（Writer::at(）、JSON を読む関数（serde_json::from_str・from_slice・
#            from_reader・from_value と、それを `use serde_json::{…}` で取り込む行）の参照がない（N2。
#            製品のコードが使うのは Writer::at_default だけ）。
#        (d) crates/input/Cargo.toml・crates/rule/Cargo.toml が fluentim-log（`../log`）に依存しない
#            （先頭が `#` の行は数えない）。
#        許可の行は置かない。
#      - 置き場所のクレート fluentim-paths（crates/paths/src）は読むだけ:
#        (a) ファイルへの書き込みの API（fcitx5 クレート・状態機械・規則のクレートと同じ File::create・
#            OpenOptions・fs::write・fs::create_dir・fs::create_dir_all・fs::rename・fs::remove_file・
#            fs::copy・fs::hard_link・fs::set_permissions・fopen・ofstream と DirBuilder）がない。
#        (b) 環境変数を読む（env::var・env::var_os・env::vars・env::vars_os）のは
#            `env::var_os("XDG_CONFIG_HOME")` のように名前を文字列で書いた XDG_CONFIG_HOME・
#            XDG_DATA_HOME・HOME だけ。
#        許可の行は置かない。
#      先頭の空白の後が `//` の行（`///`・`//!` を含むコメント）は数えない。
#   4. crates — `cargo tree --workspace --locked --offline -e normal --target all` に reqwest・ureq・
#      hyper・curl・isahc・eframe（とそれで始まる名前の crate）がない（Windows だけの依存も見る）。
#   5. deps — 依存のソース: `cargo metadata --format-version 1 --locked --offline
#      --filter-platform <対象>` の resolve で、対象は x86_64-unknown-linux-gnu と
#      x86_64-pc-windows-msvc の 2 つ（2 つの対象で見つかった箇所の和が許可リストと一致すること。
#      Windows だけの依存の行もこの和に入る。Windows の対象は Windows だけの依存を取得済みであること:
#      `cargo fetch --locked --target x86_64-pc-windows-msvc`）。
#      ワークスペースのメンバーから
#      通常の辺（dep_kinds[].kind が null）で届く外部の crate（source が null でないもの。
#      ワークスペースのメンバーは検査 3 が見る）を読む。lib・proc-macro の target は src_path の
#      ディレクトリの下の .rs（bin/・tests/・benches/・examples/ は除く）、build script はその
#      1 ファイル。`//` で始まる行は数えない。数えるパターン:
#        exec_cmd  Command::new（std::process の Command を import したファイルだけ）
#        socket    TcpStream UdpSocket TcpListener UnixStream UnixListener UnixDatagram
#                  tokio::net mio::net libc::socket libc::connect
#        exec_libc libc::exec* libc::fork libc::posix_spawn* libc::system libc::popen
#        dlopen    Library::new
#      (role, crate, version, path, pattern, count) の集合が scripts/privacy-allowlist.tsv と
#      完全に一致すること。新しい箇所・箇所数の変化・もう見つからない許可の行はどれも落ち、
#      差分を出す。
#
#   6. settings — 設定アプリ（settings/、IME とは別の Cargo のワークスペース。docs/settings-ui-plan.md）:
#      - settings/ のソースに検査 3 と同じ通信の語・Windows の通信の API がなく、http_client・
#        Command::new・環境変数を読む語もない。開く URL は open_url(REPOSITORY) の 1 つだけ。
#      - ファイルに書く API は settings/src/file.rs の外にない（書くのは config.txt と words.tsv だけ）。
#      - 配る 2 つの対象に組み込まれる crate（cargo tree -e normal --target <対象>）に、検査 4 の
#        HTTP クライアントがない。Cargo.lock には載るので、対象ごとの木で見る。
#      - 外から操作する機能が無効: gpui-kit・gpui などの driver・driver-in-release（ソケットで操作を
#        受ける）・hot-reload（TCP で受けたコードを当てる）・test-support・inspector・profiler。
#      - 依存のソースの箇所が scripts/privacy-settings-allowlist.tsv と完全に一致する（検査 5 と同じ
#        走査と書き方。cargo metadata は組み込まれない任意の依存も数えるので、上の木にある crate に絞る）。
#      取得: (cd settings && cargo fetch --locked --target x86_64-unknown-linux-gnu
#      --target x86_64-pc-windows-msvc) を一度。
#
# 静的な走査の限界: ソースの文字列を読むだけなので、マクロ展開・別名の import
# （`use std::process::Command as C` の後の `C::new`）・行をまたぐパス・build script が
# 生成するコードを通る呼び出しは見えない。/* */ のブロックコメントの中の語は数える。
# 到達は呼び出しのグラフで証明しないので、許可リストの各行に fluentim から届かない、または
# 害がない理由を書く。
#
# 許可リストの書き方（N11。広く取りすぎて実質的に何も検査しなくならないように）:
#   - どの許可リストも 1 行 1 ファイル（検査 5 と検査 3 は 1 パターンと箇所数も）で、理由の列を
#     空にしない。`*`・`?` などのワイルドカード、ディレクトリ単位、crate 全体の許可は書けず、
#     そういう行を読み込むとこの台本が落ちる。
#   - scripts/privacy-allowlist.tsv（検査 5）: タブ区切り 7 列
#     role crate version path pattern count reason。照合は reason を除く 6 列の完全一致。
#     依存を更新して差分が出たら、増えた・変わった箇所のソースを読んで届くかを確かめ、
#     理由を書いた行に直して、その理由を書いたコミットで更新する。
#   - scripts/privacy-settings-allowlist.tsv（検査 6）: 上と同じ列と書き方。
#   - scripts/privacy-tsv-allowlist.tsv（検査 2）: タブ区切り 2 列 path reason。追跡してよい
#     *.tsv を 1 ファイルずつ名指しする。
#   - CODE_COMMAND_ALLOW（検査 3、この台本の中）: "path<TAB>count<TAB>reason" の配列。
#     いまは 1 件（crates/tsf/build.rs: ビルドのときに llvm-rc で版の情報を作る）。
#
# 環境変数:
#   CHECK_PRIVACY_ONLY       tree,index,code,crates,deps,settings のカンマ区切りの部分集合（既定はすべて）
#   CHECK_PRIVACY_SCOPE      all | generated（検査 1、上を見る）
#   CHECK_PRIVACY_ALLOWLIST  検査 5 の許可リスト（既定は scripts/privacy-allowlist.tsv）
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO"

# 検査 3 の Command::new の許可。1 要素 = "path<TAB>count<TAB>reason"。
CODE_COMMAND_ALLOW=(
  $'crates/tsf/build.rs\t1\tビルドのときだけホストで llvm-rc を走らせ、DLL と fluentim-setup.exe の版の情報（VERSIONINFO）を作る。DLL にも EXE にも入らない'
)

SCOPE="${CHECK_PRIVACY_SCOPE:-all}"
case "$SCOPE" in
  all | generated) ;;
  *) printf 'check-privacy: error: CHECK_PRIVACY_SCOPE は all か generated です（%s）\n' "$SCOPE" >&2; exit 2 ;;
esac

ONLY="${CHECK_PRIVACY_ONLY:-tree,index,code,crates,deps,settings}"
declare -A RUN=()
IFS=',' read -r -a _only <<< "$ONLY"
for c in "${_only[@]}"; do
  case "$c" in
    tree | index | code | crates | deps | settings) RUN[$c]=1 ;;
    *) printf 'check-privacy: error: CHECK_PRIVACY_ONLY は tree・index・code・crates・deps・settings のカンマ区切りです（%s）\n' "$c" >&2; exit 2 ;;
  esac
done
want() { [ -n "${RUN[$1]:-}" ]; }

ALLOWLIST="${CHECK_PRIVACY_ALLOWLIST:-$REPO/scripts/privacy-allowlist.tsv}"
TSV_ALLOWLIST="scripts/privacy-tsv-allowlist.tsv"
SETTINGS_ALLOWLIST="scripts/privacy-settings-allowlist.tsv"

fail=0
bad() { printf 'check-privacy: NG %s\n' "$*" >&2; fail=1; }
ok() { printf 'check-privacy: ok %s\n' "$*" >&2; }

# 検査 2 の辞書・モデル・ログの規則の例外: パイプラインが追跡する検証台帳（出荷のたびにアーカイブへ
# 1 本ずつ移る）。いまの台帳はパス全体の完全一致、アーカイブの台帳はパス全体に当てる正規表現だけ。
readonly INDEX_DATA_EXEMPT=".project/build/verify-ledger.jsonl"
readonly INDEX_DATA_EXEMPT_ARCHIVED_RE='^\.project/archive/[0-9]{3}-[a-z0-9-]+/build/verify-ledger\.jsonl$'
readonly INDEX_DATA_EXEMPT_ARCHIVED_SHAPE=".project/archive/NNN-slug/build/verify-ledger.jsonl"

# 検査 2 で追跡してよい検証台帳のパスか。
is_index_data_exempt() {
  [ "$1" = "$INDEX_DATA_EXEMPT" ] && return 0
  local LC_ALL=C # [a-z] を ASCII の小文字だけに当てる
  [[ "$1" =~ $INDEX_DATA_EXEMPT_ARCHIVED_RE ]]
}

# 辞書・モデル・ログの拡張子。
is_data_file() {
  case "$1" in
    *.dict | *.dic | *.safetensors | *.swz | *.gguf | *.jsonl | *.log) return 0 ;;
  esac
  return 1
}

# 作業ツリーに出てはいけない生成物のパス（検査 1 の generated）。
is_generated() {
  case "$1" in
    target | target/* | result | result-* | data | data/* | third_party | third_party/*) return 0 ;;
  esac
  is_data_file "$1"
}

# 1 つのファイルの相対パスか（ワイルドカード・ディレクトリ・絶対パス・.. を許さない）。
is_one_file_path() {
  local p="$1" ext="$2"
  case "$p" in
    '' | /* | */ | *'*'* | *'?'* | *'['* | *']'* | *'{'* | *'}'* | *' '*) return 1 ;;
  esac
  [[ "$p" =~ (^|/)\.\.?(/|$) ]] && return 1
  [[ "$p" == *"$ext" ]] || return 1
  return 0
}

# --- 1. 作業ツリー --------------------------------------------------------------

if want tree; then
  if [ "$SCOPE" = all ]; then
    status="$(git status --porcelain)"
    if [ -n "$status" ]; then
      bad "tree: git status --porcelain が空ではありません:"
      printf '%s\n' "$status" >&2
    else
      ok "tree: git status --porcelain は空"
    fi
  else
    hits=()
    # -z: 項目は NUL 区切り。改名・複写は元のパスを次の項目に持つ。
    while IFS= read -r -d '' entry; do
      xy="${entry:0:2}"
      path="${entry:3}"
      if is_generated "$path"; then hits+=("$path"); fi
      if [[ "$xy" == R* || "$xy" == C* ]]; then
        IFS= read -r -d '' src || true
        if is_generated "$src"; then hits+=("$src"); fi
      fi
    done < <(git status --porcelain=v1 -z --untracked-files=all)
    if [ "${#hits[@]}" -gt 0 ]; then
      bad "tree: git status に生成物・辞書・モデルのパスがあります:"
      printf '  %s\n' "${hits[@]}" >&2
    else
      ok "tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）"
    fi
  fi
fi

# --- 2. 追跡ファイル ------------------------------------------------------------

# 範囲外のクレートと通信の部分。末尾が / のものはディレクトリ、それ以外は 1 ファイル。
# crates/tsf/ は Windows 版のプログラム（docs/windows-plan.md の M003）で範囲に入ったので外した。
# 中身は検査 3 が見る（通信の API・ファイルへの書き込みの API がない）。
REMOVED_PATHS=(
  crates/tsf-shim/ crates/macos/ crates/android/ crates/installer/ crates/settings/ crates/ui/
  android/ macos/
  crates/engine/
  crates/engine/src/simeji.rs
  crates/engine/src/reports.rs
  crates/settings/src/update.rs
  crates/engine/src/session.rs
  crates/engine/src/session/
  crates/engine/tests/session.rs
  crates/fcitx5/cpp/ui.cpp
)

# privacy-tsv-allowlist.tsv を読み、名指しのパスを 1 行ずつ出す。書き方の誤りは行番号つきで報告する。
read_tsv_allowlist() {
  local file="$1" n=0 line path reason rest err=0
  if [ ! -f "$file" ]; then
    printf 'check-privacy:   %s がありません\n' "$file" >&2
    return 1
  fi
  while IFS= read -r line || [ -n "$line" ]; do
    n=$((n + 1))
    [[ "$line" =~ ^# || "$line" =~ ^[[:space:]]*$ ]] && continue
    IFS=$'\t' read -r path reason rest <<< "$line"
    if [ -n "${rest:-}" ] || [[ "$line" != *$'\t'* ]]; then
      printf 'check-privacy:   %s:%d: 列の数が 2（path reason）ではありません\n' "$file" "$n" >&2; err=1
    elif ! is_one_file_path "$path" .tsv; then
      printf 'check-privacy:   %s:%d: path が 1 つの .tsv ファイルの相対パスではありません（ワイルドカード・ディレクトリは書けません）\n' "$file" "$n" >&2; err=1
    elif [[ ! "$reason" =~ [^[:space:]] ]]; then
      printf 'check-privacy:   %s:%d: reason が空です\n' "$file" "$n" >&2; err=1
    else
      printf '%s\n' "$path"
    fi
  done < "$file"
  return "$err"
}

if want index; then
  mapfile -d '' -t tracked_all < <(git ls-files -z)
  data_hits=()
  for path in "${tracked_all[@]}"; do
    is_index_data_exempt "$path" && continue
    if is_data_file "$path"; then data_hits+=("$path"); fi
  done
  if [ "${#data_hits[@]}" -gt 0 ]; then
    bad "index: git ls-files に辞書・モデル・ログのファイルがあります:"
    printf '  %s\n' "${data_hits[@]}" >&2
  else
    ok "index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 $INDEX_DATA_EXEMPT と $INDEX_DATA_EXEMPT_ARCHIVED_SHAPE（NNN は数字 3 桁、slug は小文字・数字・-）だけ）"
  fi

  if ! tsv_named="$(read_tsv_allowlist "$TSV_ALLOWLIST")"; then
    bad "index: 許可リスト $TSV_ALLOWLIST の書き方が正しくありません（上の行番号を見てください）"
  else
    declare -A tsv_ok=([scripts/privacy-allowlist.tsv]=1 [scripts/privacy-settings-allowlist.tsv]=1 [scripts/privacy-tsv-allowlist.tsv]=1)
    declare -A is_tracked=()
    for path in "${tracked_all[@]}"; do is_tracked[$path]=1; done
    stale=()
    while IFS= read -r path; do
      [ -n "$path" ] || continue
      tsv_ok[$path]=1
      [ -n "${is_tracked[$path]:-}" ] || stale+=("$path")
    done <<< "$tsv_named"
    tsv_hits=()
    for path in "${tracked_all[@]}"; do
      case "$path" in *.tsv) [ -n "${tsv_ok[$path]:-}" ] || tsv_hits+=("$path") ;; esac
    done
    if [ "${#tsv_hits[@]}" -gt 0 ] || [ "${#stale[@]}" -gt 0 ]; then
      bad "index: 追跡している *.tsv が $TSV_ALLOWLIST の名指しと一致しません:"
      [ "${#tsv_hits[@]}" -eq 0 ] || printf '  名指しにない: %s\n' "${tsv_hits[@]}" >&2
      [ "${#stale[@]}" -eq 0 ] || printf '  名指しにあるが追跡されていない: %s\n' "${stale[@]}" >&2
    else
      ok "index: 追跡している *.tsv は名指しした同梱データと許可リストだけ"
    fi
  fi

  removed_hits=()
  for path in "${tracked_all[@]}"; do
    for r in "${REMOVED_PATHS[@]}"; do
      if [[ "$r" == */ ]]; then
        [[ "$path" == "$r"* ]] && { removed_hits+=("$path"); break; }
      else
        [[ "$path" == "$r" ]] && { removed_hits+=("$path"); break; }
      fi
    done
  done
  if [ "${#removed_hits[@]}" -gt 0 ]; then
    bad "index: 範囲外のクレート・通信の部分・旧 Session のパスに追跡ファイルがあります:"
    printf '  %s\n' "${removed_hits[@]}" >&2
  else
    ok "index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない"
  fi
fi

# --- 3. crates/ のソース ----------------------------------------------------------

# grep -n の出力は "file:line:text"。text がコメントだけの行（先頭の空白の後が //）を落とす。
drop_comment_lines() { grep -vE '^[^:]+:[0-9]+:[[:space:]]*//' || true; }

# 追跡している crates/ の下のソースから、パターン（ERE）に当たる行を出す。$1 は ERE、残りはパス接頭辞。
grep_sources() {
  local re="$1"; shift
  git ls-files -z -- "$@" \
    | { grep -zE '\.(rs|c|cc|cpp|h)$' || true; } \
    | xargs -0 -r grep -nHE -- "$re" \
    | drop_comment_lines
}

# 通信の語（検査 3 と 6）。
net_re='\b(curl|simeji|TcpStream|UdpSocket|TcpListener|reqwest|ureq|hyper|isahc|deleteSurroundingText|delete_surrounding_text|surroundingText)\b|std::net\b'
# Windows の通信の API と、windows クレートの通信の機能。
win_net_re='\b(WinHttp[A-Za-z]*|Internet(Open|Connect|ReadFile|OpenUrl)[A-Za-z]*|HttpOpenRequest[A-Za-z]*|HttpSendRequest[A-Za-z]*|URLDownloadTo[A-Za-z]*|WSAStartup|WSASocket[A-Za-z]*|getaddrinfo|GetAddrInfo[A-Za-z]*|Win32_Networking[A-Za-z_]*|Win32_NetworkManagement[A-Za-z_]*)\b'

if want code; then
  net_hits="$(grep_sources "$net_re" crates/ || true)"
  if [ -n "$net_hits" ]; then
    bad "code: crates/ のソースに通信・HTTP クライアント・surrounding text の語があります:"
    printf '%s\n' "$net_hits" >&2
  else
    ok "code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない"
  fi

  # Windows の通信の API と機能は Cargo.toml も見る。
  win_net_hits="$( { grep_sources "$win_net_re" crates/; git ls-files -z -- 'crates/*Cargo.toml' | xargs -0 -r grep -nHE -- "$win_net_re"; } || true)"
  if [ -n "$win_net_hits" ]; then
    bad "code: crates/ のソースか Cargo.toml に Windows の通信の API・機能があります:"
    printf '%s\n' "$win_net_hits" >&2
  else
    ok "code: crates/ のソースと Cargo.toml に WinHttp・WinINet・URLDownloadTo・Winsock・Win32_Networking の語はない"
  fi

  # Command::new の許可（N11 の形を確かめてから使う）。
  declare -A cmd_allow=()
  allow_bad=0
  for entry in "${CODE_COMMAND_ALLOW[@]}"; do
    IFS=$'\t' read -r a_path a_count a_reason a_rest <<< "$entry"
    if [ -n "${a_rest:-}" ] || ! is_one_file_path "$a_path" '' || [[ ! "$a_path" =~ \.(rs|c|cc|cpp|h)$ ]] \
      || [[ ! "$a_count" =~ ^[1-9][0-9]*$ ]] || [[ ! "${a_reason:-}" =~ [^[:space:]] ]]; then
      printf 'check-privacy:   CODE_COMMAND_ALLOW の要素の書き方が正しくありません: %s\n' "$entry" >&2
      allow_bad=1
    else
      cmd_allow[$a_path]="$a_count"
    fi
  done
  if [ "$allow_bad" -ne 0 ]; then
    bad "code: 検査 3 の Command::new の許可は 1 ファイル・箇所数・理由の形で書いてください"
  else
    declare -A cmd_found=()
    while IFS= read -r hit; do
      [ -n "$hit" ] || continue
      f="${hit%%:*}"
      c="$(printf '%s\n' "${hit#*:*:}" | grep -oE '\bCommand::new\b' | wc -l)"
      cmd_found[$f]=$(( ${cmd_found[$f]:-0} + c ))
    done < <(grep_sources '\bCommand::new\b' crates/ || true)
    cmd_diff=()
    for f in "${!cmd_found[@]}"; do
      [ "${cmd_allow[$f]:-0}" = "${cmd_found[$f]}" ] || cmd_diff+=("$f: 実測 ${cmd_found[$f]} 箇所、許可 ${cmd_allow[$f]:-0} 箇所")
    done
    for f in "${!cmd_allow[@]}"; do
      [ -n "${cmd_found[$f]:-}" ] || cmd_diff+=("$f: 実測 0 箇所、許可 ${cmd_allow[$f]} 箇所")
    done
    if [ "${#cmd_diff[@]}" -gt 0 ]; then
      bad "code: crates/ のソースの Command::new が許可と一致しません:"
      printf '  %s\n' "${cmd_diff[@]}" >&2
    else
      ok "code: crates/ のソースの Command::new は許可（${#CODE_COMMAND_ALLOW[@]} 件）の外にない"
    fi
  fi

  # プロセスを起こす Windows の API は、設定アプリを開く crates/tsf/src/tip/settings.rs だけ。
  proc_re='\b(CreateProcess[A-Za-z]*|ShellExecute[A-Za-z]*|WinExec)\b'
  proc_hits="$(grep_sources "$proc_re" crates/ settings/ | grep -v '^crates/tsf/src/tip/settings\.rs:' || true)"
  proc_exe="$(grep -cF '.join("fluentim-settings.exe")' crates/tsf/src/tip/settings.rs || true)"
  if [ -n "$proc_hits" ] || [ "$(grep_sources '\bCreateProcess[A-Za-z]*\(' crates/tsf/src/tip/settings.rs | wc -l)" -ne 1 ] || [ "$proc_exe" -ne 1 ]; then
    bad "code: プロセスを起こす Windows の API が、crates/tsf/src/tip/settings.rs の fluentim-settings.exe の 1 か所の外にあります:"
    printf '%s\n' "$proc_hits" >&2
  else
    ok "code: CreateProcess・ShellExecute は crates/tsf/src/tip/settings.rs の 1 か所（DLL の隣の fluentim-settings.exe）だけ"
  fi

  # ファイルへの書き込みの API も禁止の参照に含める（許可の行は置かない）。
  # 英日の判別の経路に打ち間違いの補正（correct_with_gain）と、
  # 打った語を入力をまたいで覚える口（note_typed_word。判別の直し方の学習）がない。
  ref_re='\b(ZenzReranker|with_reranker|with_history|with_user_dict|correct_with_gain|note_typed_word|UndoCommit|File::create|OpenOptions|fopen|ofstream)\b|\bfs::(write|create_dir|create_dir_all|rename|remove_file|copy|hard_link|set_permissions)\b|\b(CreateFile[AW2]?|WriteFile(Ex|Gather)?|CopyFile[A-Za-z]*|MoveFile[A-Za-z]*|DeleteFile[AW]?|CreateDirectory[A-Za-z]*|SetFileInformationByHandle)\b'
  ref_hits="$(grep_sources "$ref_re" crates/fcitx5/src/ crates/fcitx5/cpp/ crates/core/src/ crates/config/src/ crates/tsf/src/ crates/input/src/ crates/rule/src/ || true)"
  if [ -n "$ref_hits" ]; then
    bad "code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートに禁止の部分（再順位付け・学習・補正・取り消し・ファイルへの書き込み）の参照があります:"
    printf '%s\n' "$ref_hits" >&2
  else
    ok "code: fcitx5 クレート・共通の core・文字入力サービス（crates/tsf/src）・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API（Windows の CreateFile・WriteFile などを含む）の参照はない"
  fi

  # 入力ログと学習のファイル（$XDG_STATE_HOME/fluentim/log と learn）を
  # 書いてよいのは crates/log/src/writer.rs だけ、環境変数を
  # 読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（許可の行は置かない）。
  log_write_re='\b(OpenOptions|DirBuilder|File::create)\b|\bfs::(write|create_dir|create_dir_all|set_permissions|rename|remove_file|copy|hard_link)\b'
  log_write_hits="$(grep_sources "$log_write_re" crates/log/src/ | grep -v '^crates/log/src/writer\.rs:' || true)"
  if [ -n "$log_write_hits" ]; then
    bad "code: crates/log/src の crates/log/src/writer.rs の外にファイルやディレクトリを作る・書く・権限を変える API があります:"
    printf '%s\n' "$log_write_hits" >&2
  else
    ok "code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ"
  fi

  log_env_re='\benv::(var|var_os|vars|vars_os)\b'
  log_env_ok_re='\benv::(var|var_os)\("(XDG_STATE_HOME|HOME)"\)'
  log_env_bad=()
  while IFS= read -r hit; do
    [ -n "$hit" ] || continue
    f="${hit%%:*}"
    text="${hit#*:*:}"
    if [ "$f" != crates/log/src/paths.rs ]; then
      log_env_bad+=("$hit")
      continue
    fi
    all="$(printf '%s\n' "$text" | grep -oE "$log_env_re" | wc -l)"
    allowed="$(printf '%s\n' "$text" | grep -oE "$log_env_ok_re" | wc -l)"
    [ "$all" -eq "$allowed" ] || log_env_bad+=("$hit")
  done < <(grep_sources "$log_env_re" crates/log/src/ || true)
  if [ "${#log_env_bad[@]}" -gt 0 ]; then
    bad "code: crates/log/src で環境変数を読む所が crates/log/src/paths.rs の XDG_STATE_HOME・HOME の外にあります:"
    printf '%s\n' "${log_env_bad[@]}" >&2
  else
    ok "code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は \$XDG_STATE_HOME か \$HOME/.local/state の下）"
  fi

  # 置き場所のクレート fluentim-paths（crates/paths/src）は読むだけ: ファイルへの書き込みの API がなく、
  # 環境変数は XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけを読む（許可の行は置かない）。
  paths_write_re='\b(File::create|OpenOptions|DirBuilder|fopen|ofstream)\b|\bfs::(write|create_dir|create_dir_all|rename|remove_file|copy|hard_link|set_permissions)\b'
  paths_write_hits="$(grep_sources "$paths_write_re" crates/paths/src/ || true)"
  if [ -n "$paths_write_hits" ]; then
    bad "code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API があります:"
    printf '%s\n' "$paths_write_hits" >&2
  else
    ok "code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API はない"
  fi

  paths_env_ok_re='\benv::(var|var_os)\("(XDG_CONFIG_HOME|XDG_DATA_HOME|HOME)"\)'
  paths_env_bad=()
  while IFS= read -r hit; do
    [ -n "$hit" ] || continue
    text="${hit#*:*:}"
    # 許される読み方が 1 つもない行では grep が 1 を返す（pipefail で落ちないように || true）。
    all="$(printf '%s\n' "$text" | { grep -oE "$log_env_re" || true; } | wc -l)"
    allowed="$(printf '%s\n' "$text" | { grep -oE "$paths_env_ok_re" || true; } | wc -l)"
    [ "$all" -eq "$allowed" ] || paths_env_bad+=("$hit")
  done < <(grep_sources "$log_env_re" crates/paths/src/ || true)
  if [ "${#paths_env_bad[@]}" -gt 0 ]; then
    bad "code: crates/paths/src で環境変数を読む所が XDG_CONFIG_HOME・XDG_DATA_HOME・HOME の外にあります:"
    printf '%s\n' "${paths_env_bad[@]}" >&2
  else
    ok "code: crates/paths/src で環境変数を読むのは XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけ"
  fi

  # N2: fluentim の製品のコードはログを読み戻さず、書き先も選ばない。
  log_read_re='\bparse_line\b|\bWriter::at\(|\bserde_json::(from_str|from_slice|from_reader|from_value)\b|\buse[[:space:]]+serde_json::\{[^}]*\b(from_str|from_slice|from_reader|from_value)\b'
  log_read_hits="$(grep_sources "$log_read_re" crates/fcitx5/src/ crates/fcitx5/cpp/ crates/core/src/ crates/config/src/ crates/tsf/src/ crates/input/src/ crates/rule/src/ || true)"
  if [ -n "$log_read_hits" ]; then
    bad "code: fcitx5 クレート・共通の core・文字入力サービス・状態機械・規則のクレートにログの読み戻し・書き先の選択・JSON を読む関数の参照があります:"
    printf '%s\n' "$log_read_hits" >&2
  else
    ok "code: fcitx5 クレート・共通の core・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない"
  fi

  log_dep_hits=""
  for manifest in crates/input/Cargo.toml crates/rule/Cargo.toml; do
    [ -f "$manifest" ] || continue
    h="$(grep -nHE 'fluentim[-_]log|"\.\./log"' "$manifest" | grep -vE '^[^:]+:[0-9]+:[[:space:]]*#' || true)"
    [ -z "$h" ] || log_dep_hits+="$h"$'\n'
  done
  if [ -n "$log_dep_hits" ]; then
    bad "code: crates/input・crates/rule が fluentim-log に依存しています:"
    printf '%s' "$log_dep_hits" >&2
  else
    ok "code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない"
  fi

  # fluentim 独自の窓を作らない（許可の行は置かない）。
  window_re='\b(gtk_window_new|gtk_application_window_new|GtkWindow|QWidget|QWindow|QMainWindow|QQuickWindow|wl_compositor_create_surface|xdg_surface|xdg_toplevel|zwlr_layer_shell|xcb_create_window|XCreateWindow|XCreateSimpleWindow)'
  window_hits="$(grep_sources "$window_re" crates/ || true)"
  if [ -n "$window_hits" ]; then
    bad "code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）があります:"
    printf '%s\n' "$window_hits" >&2
  else
    ok "code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない"
  fi

  # 候補は CommonCandidateList だけを通る。ほかの候補の列と UserInterface の継承を拒む。
  cand_re='\bDisplayOnlyCandidateList\b|\b(class|struct)\b[^;{]*[^:]:([^:;{][^;{]*)?\b(fcitx::)?([A-Za-z_][A-Za-z0-9_]*CandidateList|CandidateList|UserInterface)\b'
  cand_hits="$(grep_sources "$cand_re" crates/fcitx5/cpp/ || true)"
  if [ -n "$cand_hits" ]; then
    bad "code: crates/fcitx5/cpp に CommonCandidateList 以外の候補の列か fcitx::UserInterface の継承があります:"
    printf '%s\n' "$cand_hits" >&2
  else
    ok "code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない"
  fi
fi

# --- 4. 依存の木 ------------------------------------------------------------------

if want crates; then
  if ! tree="$(cargo tree --workspace --locked --offline -e normal --target all 2>/dev/null)"; then
    bad "crates: cargo tree --workspace --locked --offline -e normal --target all が失敗しました（devShell の中で、依存を取得済みで実行してください）"
  else
    dep_hits="$(printf '%s\n' "$tree" | grep -E '(^|[^A-Za-z0-9_-])(reqwest|ureq|hyper|curl|isahc|eframe)[A-Za-z0-9_-]* v[0-9]' | sort -u || true)"
    if [ -n "$dep_hits" ]; then
      bad "crates: 依存の木に通信か画面のクレートがあります:"
      printf '%s\n' "$dep_hits" >&2
    else
      ok "crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない"
    fi
  fi
fi

# --- 5. 依存のソース ----------------------------------------------------------------

# 標準入力に対象ごとの cargo metadata の JSON の配列、第 1 引数に許可リスト。
# 見つかった箇所は対象ごとの和で許可リストと比べる。差分があれば非 0（3 は書き方の誤り）。
DEPS_SCAN='
import json, os, re, sys

allow_path = sys.argv[1]
# 省ける第 2 引数: 組み込まれる crate の一覧（1 行に「名前 vX.Y.Z」）。あれば、ほかの crate は見ない。
built = {tuple(l.split()[:2]) for l in open(sys.argv[2], encoding="utf-8") if l.strip()} if len(sys.argv) > 2 else None
metas = json.load(sys.stdin)

# 許可リストを読む（N11: 1 行 1 ファイル 1 パターン、箇所数と理由つき、ワイルドカードなし）。
allowed = set()
errors = []
try:
    lines = open(allow_path, encoding="utf-8").read().split("\n")
except OSError as e:
    print(f"check-privacy:   許可リストを読めません: {e}", file=sys.stderr)
    sys.exit(3)
for n, line in enumerate(lines, 1):
    if line.startswith("#") or not line.strip():
        continue
    cols = line.split("\t")
    why = None
    if len(cols) != 7:
        why = f"列の数が 7 ではありません（{len(cols)}）"
    else:
        role, crate, version, path, pattern, count, reason = cols
        if role not in ("lib", "proc-macro", "build"):
            why = "role が lib・proc-macro・build のどれでもありません"
        elif not re.fullmatch(r"[A-Za-z0-9_-]+", crate):
            why = "crate が名前ではありません（ワイルドカードは書けません）"
        elif not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+([-+][A-Za-z0-9.+-]+)?", version):
            why = "version が版ではありません"
        elif (re.search(r"[*?\[\]{}\s]", path) or not path.endswith(".rs") or path.startswith("/")
              or re.search(r"(^|/)\.\.?(/|$)", path)):
            why = "path が 1 つの .rs ファイルの相対パスではありません（ワイルドカード・ディレクトリ・crate 全体は書けません）"
        elif pattern not in ("exec_cmd", "socket", "exec_libc", "dlopen"):
            why = "pattern が exec_cmd・socket・exec_libc・dlopen のどれでもありません"
        elif not re.fullmatch(r"[1-9][0-9]*", count):
            why = "count が正の整数ではありません"
        elif not reason.strip():
            why = "reason が空です"
    if why:
        errors.append(f"check-privacy:   {allow_path}:{n}: {why}")
    else:
        allowed.add(tuple(cols[:6]))
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(3)

# ワークスペースのメンバーから通常の辺で届く外部の crate（対象ごと）。
def reachable(meta):
    nodes = {n["id"]: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
             for n in meta["resolve"]["nodes"]}
    reach = set()
    stack = list(meta["workspace_members"])
    while stack:
        i = stack.pop()
        if i in reach:
            continue
        reach.add(i)
        stack.extend(nodes.get(i, []))
    return reach

PATTERNS = {
    "socket": re.compile(r"\b(TcpStream|UdpSocket|TcpListener|UnixStream|UnixListener|UnixDatagram)\b"
                         r"|\b(tokio|mio)::net\b|\blibc::(socket|connect)\b"),
    "exec_libc": re.compile(r"\blibc::(exec[a-z]*|fork|posix_spawn[a-z]*|system|popen)\b"),
    "dlopen": re.compile(r"\bLibrary::new\b"),
}
IMPORTS_COMMAND = re.compile(r"std::process::(\{[^}]*\bCommand\b|Command\b)|process::Command\b")
COMMAND_NEW = re.compile(r"\bCommand::new\b")
SKIP_DIRS = {"bin", "tests", "benches", "examples"}

files = set()
for meta in metas:
    reach = reachable(meta)
    for p in meta["packages"]:
        if p["source"] is None or p["id"] not in reach:
            continue
        if built is not None and (p["name"], "v" + p["version"]) not in built:
            continue
        root = os.path.dirname(p["manifest_path"])
        for t in p["targets"]:
            kinds = t["kind"]
            if "custom-build" in kinds:
                role = "build"
            elif "proc-macro" in kinds:
                role = "proc-macro"
            elif any(k in ("lib", "rlib", "dylib", "cdylib", "staticlib") for k in kinds):
                role = "lib"
            else:
                continue
            if role == "build":
                files.add((role, p["name"], p["version"], root, t["src_path"]))
                continue
            for d, subdirs, names in os.walk(os.path.dirname(t["src_path"])):
                subdirs[:] = sorted(s for s in subdirs if s not in SKIP_DIRS)
                for name in names:
                    if name.endswith(".rs"):
                        files.add((role, p["name"], p["version"], root, os.path.join(d, name)))

found = set()
for role, crate, version, root, f in files:
    try:
        with open(f, encoding="utf-8", errors="replace") as fh:
            text = "\n".join(l for l in fh.read().split("\n") if not l.lstrip().startswith("//"))
    except OSError:
        continue
    rel = os.path.relpath(f, root)
    counts = {"exec_cmd": len(COMMAND_NEW.findall(text)) if IMPORTS_COMMAND.search(text) else 0}
    for k, rx in PATTERNS.items():
        counts[k] = sum(1 for _ in rx.finditer(text))
    for k in ("exec_cmd", "socket", "exec_libc", "dlopen"):
        if counts[k] > 0:
            found.add((role, crate, version, rel, k, str(counts[k])))

only_allowed = sorted(allowed - found)
only_found = sorted(found - allowed)
if only_allowed or only_found:
    for row in only_allowed:
        print("  - " + "\t".join(row), file=sys.stderr)
    for row in only_found:
        print("  + " + "\t".join(row), file=sys.stderr)
    sys.exit(1)
print(len(found))
'

if want deps; then
  if ! command -v python3 > /dev/null 2>&1; then
    bad "deps: python3 がありません（devShell の中で実行してください）"
  else
    metas=()
    meta_ok=1
    for platform in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
      if ! m="$(cargo metadata --format-version 1 --locked --offline --filter-platform "$platform" 2>/dev/null)"; then
        bad "deps: $platform: cargo metadata --locked --offline が失敗しました（devShell の中で、依存を取得済みで実行してください。Windows の対象は cargo fetch --locked --target x86_64-pc-windows-msvc を一度）"
        meta_ok=0
        continue
      fi
      metas+=("$m")
    done
    if [ "$meta_ok" -eq 1 ]; then
      rc=0
      count="$(printf '[%s,%s]' "${metas[0]}" "${metas[1]}" | python3 -I -c "$DEPS_SCAN" "$ALLOWLIST")" || rc=$?
      case "$rc" in
        0) ok "deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（x86_64-unknown-linux-gnu と x86_64-pc-windows-msvc の和、${count} 件）" ;;
        3) bad "deps: 許可リスト $ALLOWLIST の書き方が正しくありません（上の行番号を見てください）" ;;
        *) bad "deps: 依存のソースの外部コマンド・通信・動的ロードの箇所が許可リスト $ALLOWLIST と一致しません（x86_64-unknown-linux-gnu と x86_64-pc-windows-msvc の和。- は許可リストだけ、+ は実測だけ）" ;;
      esac
    fi
  fi
fi

# --- 6. 設定アプリ（settings/） ------------------------------------------------------

if want settings; then
  s_bad_re="$net_re"'|\b(http_client|HttpClient|Command::new|env::(var|var_os|vars|vars_os))\b'
  s_hits="$( { grep_sources "$s_bad_re" settings/; grep_sources "$win_net_re" settings/; git ls-files -z -- settings/Cargo.toml | xargs -0 -r grep -nHE -- "$win_net_re"; } || true)"
  s_urls="$(grep_sources '\bopen_url\(' settings/ | grep -vF 'open_url(REPOSITORY)' || true)"
  if [ -n "$s_hits$s_urls" ]; then
    bad "settings: settings/ のソースか Cargo.toml に通信・コマンドの起動・環境変数・REPOSITORY 以外の URL を開く所があります:"
    printf '%s\n' "$s_hits" "$s_urls" >&2
  else
    ok "settings: settings/ のソースに通信・HTTP クライアント・Command::new・環境変数の語はなく、開く URL は REPOSITORY だけ"
  fi

  s_write_re='\b(File::(create|create_new|options)|OpenOptions|DirBuilder)\b|\bfs::(write|create_dir|create_dir_all|rename|remove_file|remove_dir|remove_dir_all|copy|hard_link|set_permissions)\b|\b(CreateFile[AW2]?|WriteFile(Ex|Gather)?|CopyFile[A-Za-z]*|MoveFile[A-Za-z]*|DeleteFile[AW]?|CreateDirectory[A-Za-z]*|SetFileInformationByHandle)\b'
  s_write_hits="$(grep_sources "$s_write_re" settings/ | grep -v '^settings/src/file\.rs:' || true)"
  if [ -n "$s_write_hits" ]; then
    bad "settings: settings/src/file.rs の外にファイルへ書く API があります:"
    printf '%s\n' "$s_write_hits" >&2
  else
    ok "settings: ファイルへ書く API は settings/src/file.rs（config.txt と words.tsv を書く所）の中だけ"
  fi

  s_built=""
  s_metas=()
  s_ok=1
  for platform in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
    if ! tree="$(cd settings && cargo tree --locked --offline -e normal --target "$platform" --prefix none -f '{p} [{f}]' 2>/dev/null)" \
      || ! m="$(cd settings && cargo metadata --format-version 1 --locked --offline --filter-platform "$platform" 2>/dev/null)"; then
      bad "settings: $platform: settings/ の cargo tree か cargo metadata が失敗しました（devShell の中で実行してください。取得は (cd settings && cargo fetch --locked --target x86_64-unknown-linux-gnu --target x86_64-pc-windows-msvc) を一度）"
      s_ok=0
      continue
    fi
    s_built+="$tree"$'\n'
    s_metas+=("$m")
  done
  if [ "$s_ok" -eq 1 ]; then
    s_http="$(printf '%s' "$s_built" | grep -E '^(reqwest|ureq|hyper|curl|isahc)[A-Za-z0-9_-]* v[0-9]' | sort -u || true)"
    if [ -n "$s_http" ]; then
      bad "settings: 設定アプリに組み込まれる crate に HTTP クライアントがあります:"
      printf '%s\n' "$s_http" >&2
    else
      ok "settings: 設定アプリに組み込まれる crate に reqwest・ureq・hyper・curl・isahc はない"
    fi

    s_feat="$(printf '%s' "$s_built" | grep -E '^gpui[A-Za-z0-9_-]* v.*[[,](driver|driver-in-release|hot-reload|test-support|inspector|profiler)[],]' | sort -u || true)"
    if [ -n "$s_feat" ]; then
      bad "settings: 外から操作する機能か開発用の機能が有効です:"
      printf '%s\n' "$s_feat" >&2
    else
      ok "settings: gpui・gpui-kit の driver・hot-reload・test-support・inspector・profiler は無効"
    fi

    if ! command -v python3 > /dev/null 2>&1; then
      bad "settings: python3 がありません（devShell の中で実行してください）"
    else
      rc=0
      count="$(printf '[%s,%s]' "${s_metas[0]}" "${s_metas[1]}" | python3 -I -c "$DEPS_SCAN" "$SETTINGS_ALLOWLIST" <(printf '%s' "$s_built"))" || rc=$?
      case "$rc" in
        0) ok "settings: 依存のソースの外部コマンド・通信・動的ロードの箇所は $SETTINGS_ALLOWLIST と一致（2 つの対象の和、${count} 件）" ;;
        3) bad "settings: 許可リスト $SETTINGS_ALLOWLIST の書き方が正しくありません（上の行番号を見てください）" ;;
        *) bad "settings: 依存のソースの箇所が許可リスト $SETTINGS_ALLOWLIST と一致しません（- は許可リストだけ、+ は実測だけ）" ;;
      esac
    fi
  fi
fi

if [ "$fail" -ne 0 ]; then
  printf 'check-privacy: 失敗\n' >&2
  exit 1
fi
printf 'check-privacy: すべて ok\n' >&2
