#!/usr/bin/env bash
# Windows 版の候補の窓・編集モード・config.txt（docs/windows-plan.md の M004）を VM で確かめる。
#
#   bash scripts/vm/edit-check.sh [.#tsf-windows の出力。既定は nix build で作る]
#     リポジトリのルートで走らせる。scripts/vm/tsf-check.sh と同じく preflight、ビルド、
#     開発用の登録（C:\Program Files\fluentim-dev\<hash>\）をしてから、打つ先
#     （FLUENTIM_TSF_TARGETS、既定 notepad edge）ごとに次の場面を打つ。キーの書き方は
#     tsf-check.sh の FLUENTIM_TSF_KEYS と同じ（\w は 2 秒待つ）。
#
#     1. candidate  kyou\w\J\J\U\E\w\n
#        Ctrl+J で候補の窓が出る（UI Automation の AutomationId が IME_Candidate_Window、
#        種類が List、打つ先と同じプロセス、名前は選んでいる候補）。もう一度 Ctrl+J で
#        名前が変わり、↑ で最初の名前に戻り、Escape で窓が消える。読み戻しに英字が残らない。
#     2. click      kyouhaiitenki\w\J\C\K\w\E\w\n
#        候補の窓の最後の行をクリックすると、選んでいる候補がそれに変わり、打つ先が前面の
#        ままである。Ctrl+K でその候補が確定し（読み戻しに入る）、次の文節の候補の窓が出る。
#        Escape で消える。
#     3. edit       kyouhatenki\w\J\b\L\w\n\w\n
#        候補の窓で BackSpace を押すと、選んでいる候補の範囲が打ったとおりの英字になり
#        （編集モード。窓は消え、1 つ目の Enter の前の読み戻しに英字がある）、← で動いても
#        確定せず、1 つ目の Enter は編集を終えるだけでアプリに届かない
#        （2 つ目の Enter の前の読み戻しに英字も改行もない）。2 つ目の Enter で確定して改行
#        される。
#     4. keys       kyou\w\n\Zkyou\w\n\Qkyou\w\n\Mkyou\w\n\Qkyou\w\H\E\w\n
#        半角/全角（\Z）でオフ、漢字（\Q。Windows が開閉の状態を切り替え、fluentim がそれに
#        従う）でオン、無変換（\M）でオフ、漢字でオン。読み戻しの 5 行が 日本語・kyou・
#        日本語・kyou・日本語 になる。変換キー（\H）は Ctrl+J と同じく候補の窓を出す。
#     5. config     %APPDATA%\fluentim\config.txt に threshold_nats = 1000 を書いてから
#        kyouhaiitenki\w\n。どの文節も確定の条件を満たさないので、1 つ目の Enter の前の
#        読み戻しは 〔 で始まる（何も確定していない）。続けて config.txt を戻して同じキーを
#        打ち、既定では 〔 より前に確定した文字があることも確かめる。
#        もとの config.txt は %APPDATA%\fluentim\config.txt.edit-check に退かして終わりに戻す
#        （なかったときは消す）。
#
# 結果: すべて通れば edit-check: ok、0。だめなら edit-check: FAIL <理由>、1。
# 環境変数は tsf-check.sh と同じ（FLUENTIM_VM_SSH、FLUENTIM_TSF_WAIT_MS、FLUENTIM_TSF_TARGETS）。
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=edit-check
# shellcheck source=tsf-check.sh
. "$HERE/tsf-check.sh"

CFG='%APPDATA%\fluentim'

field() {
  spike_field "$1" "$tmp/result.txt"
}

# 候補の窓の記録 "<名前> | pid=<same|other> | <種類> | <幅>x<高さ>" の名前。
cand_name() {
  printf '%s' "$1" | sed 's/ | pid=.*$//'
}

# 候補の窓が見えていて、打つ先のプロセスの List であること。
expect_shown() {
  local n="$1" v
  v="$(field "cand_$n")"
  case "$v" in
    *" | pid=same | ControlType.List | "*) ;;
    *) fail "$2: cand_$n is \"$v\" (want a shown list of the target)" ;;
  esac
  [ -n "$(cand_name "$v")" ] || fail "$2: cand_$n has no name"
}

expect_none() {
  local v
  v="$(field "cand_$1")"
  [ "$v" = none ] || fail "$2: cand_$1 is \"$v\" (want none)"
}

has_letters() {
  printf '%s' "$(tsf_text "$1")" | grep -q '[A-Za-z]'
}

scene_candidate() {
  local target="$1" what="candidate on $1" a b c
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyou\w\J\J\U\E\w\n'
  expect_shown 1 "$what"
  expect_shown 2 "$what"
  expect_shown 3 "$what"
  expect_none 4 "$what"
  a="$(cand_name "$(field cand_1)")"
  b="$(cand_name "$(field cand_2)")"
  c="$(cand_name "$(field cand_3)")"
  [ "$a" != "$b" ] || fail "$what: Ctrl+J did not move from \"$a\""
  [ "$a" = "$c" ] || fail "$what: Up gave \"$c\", not \"$a\""
  ! has_letters "$(field readback)" || fail "$what: readback \"$(field readback)\" has ASCII letters"
  echo "$TAG: ok $what ($a -> $b -> $c)"
}

scene_click() {
  local target="$1" what="click on $1" a b readback
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyouhaiitenki\w\J\C\K\w\E\w\n'
  expect_shown 1 "$what"
  expect_shown 2 "$what"
  expect_shown 3 "$what"
  expect_none 4 "$what"
  a="$(cand_name "$(field cand_1)")"
  b="$(cand_name "$(field cand_2)")"
  [ "$a" != "$b" ] || fail "$what: the click did not select another candidate (\"$a\")"
  [ "$(field foreground_after_click)" = target ] || fail "$what: the click took the foreground"
  readback="$(tsf_text "$(field readback)")"
  case "$readback" in
    *"$b"*) ;;
    *) fail "$what: readback \"$readback\" lacks the clicked \"$b\"" ;;
  esac
  ! has_letters "$readback" || fail "$what: readback \"$readback\" has ASCII letters"
  echo "$TAG: ok $what ($a -> $b)"
}

scene_edit() {
  local target="$1" what="edit on $1" one two last
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyouhatenki\w\J\b\L\w\n\w\n'
  expect_shown 1 "$what"
  expect_none 2 "$what"
  one="$(field before_enter_1)"
  two="$(field before_enter_2)"
  last="$(field readback)"
  has_letters "$one" || fail "$what: before the first Enter \"$one\" shows no keystrokes (edit mode)"
  ! has_letters "$two" || fail "$what: after the first Enter \"$two\" still has ASCII letters"
  case "$two" in
    *'\r'* | *'\n'*) fail "$what: the first Enter reached the application (\"$two\")" ;;
  esac
  case "$last" in
    *'\r' | *'\n') ;;
    *) fail "$what: the second Enter did not reach the application (\"$last\")" ;;
  esac
  ! has_letters "$last" || fail "$what: readback \"$last\" has ASCII letters"
  echo "$TAG: ok $what"
}

# 1 つ目の Enter の前の読み戻しで、最初の 〔 より前の部分。
before_bracket() {
  local v
  v="$(tsf_text "$(field before_enter_1)")"
  printf '%s' "${v%%〔*}"
}

config_backup() {
  spike_ssh "(if not exist \"$CFG\" mkdir \"$CFG\") & (if exist \"$CFG\\config.txt\" move /y \"$CFG\\config.txt\" \"$CFG\\config.txt.edit-check\" >nul)" >/dev/null
  CONFIG_SAVED=1
}

config_restore() {
  [ "${CONFIG_SAVED:-0}" = 1 ] || return 0
  spike_ssh "(del /q \"$CFG\\config.txt\" 2>nul) & (if exist \"$CFG\\config.txt.edit-check\" move /y \"$CFG\\config.txt.edit-check\" \"$CFG\\config.txt\" >nul)" >/dev/null
  CONFIG_SAVED=0
}

scene_keys() {
  local target="$1" what="keys on $1" lines
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyou\w\n\Zkyou\w\n\Qkyou\w\n\Mkyou\w\n\Qkyou\w\H\E\w\n'
  expect_shown 1 "$what"
  expect_none 2 "$what"
  # 改行（\r か \n）で区切った行の並び。
  lines="$(field readback | sed 's/\\r\\n/|/g; s/\\[rn]/|/g')"
  local IFS='|' i=0 l
  for l in $lines; do
    i=$((i + 1))
    case "$i" in
      2 | 4) [ "$l" = kyou ] || fail "$what: line $i is \"$l\" (want kyou: direct input)" ;;
      1 | 3 | 5) ! has_letters "$l" && [ -n "$l" ] || fail "$what: line $i is \"$l\" (want Japanese)" ;;
    esac
  done
  [ "$i" -ge 5 ] || fail "$what: readback \"$(field readback)\" has $i lines"
  echo "$TAG: ok $what"
}

scene_config() {
  local target="$1" what="config on $1" head
  config_backup
  spike_ssh "echo threshold_nats = 1000> \"$CFG\\config.txt\"" >/dev/null
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyouhaiitenki\w\n'
  head="$(before_bracket)"
  [ -z "$head" ] || fail "$what: with threshold_nats = 1000 \"$head\" was committed before 〔"
  config_restore
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kyouhaiitenki\w\n'
  head="$(before_bracket)"
  [ -n "$head" ] || fail "$what: without config.txt nothing was committed before 〔"
  echo "$TAG: ok $what"
}

edit_main() {
  cd "$HERE/../.." || exit 1
  if [ "$#" -gt 1 ]; then
    echo "usage: edit-check.sh [TSF_WINDOWS_OUTPUT]" >&2
    exit 2
  fi
  tmp="$(mktemp -d)"
  trap 'config_restore; spike_task_delete; tsf_edge_cleanup; spike_remote_cleanup; rm -rf "$tmp"' EXIT
  trap 'exit 130' INT TERM HUP
  SPIKE_TASK=""
  SPIKE_RDIR=""
  tsf_preflight
  tsf_install "$@"
  local target
  for target in $TARGETS; do
    scene_candidate "$target"
    scene_click "$target"
    scene_edit "$target"
    scene_keys "$target"
    scene_config "$target"
  done
  echo "$TAG: ok"
}

edit_main "$@"
