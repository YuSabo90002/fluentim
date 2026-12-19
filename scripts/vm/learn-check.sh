#!/usr/bin/env bash
# Windows 版の学習と秘密欄の判定（docs/windows-plan.md の M005）を VM で確かめる。
#
#   bash scripts/vm/learn-check.sh [.#tsf-windows の出力。既定は nix build で作る]
#     リポジトリのルートで走らせる。scripts/vm/tsf-check.sh と同じく preflight、ビルド、
#     開発用の登録をしてから、学習のファイルの置き場 %LOCALAPPDATA%\fluentim\learn を
#     %LOCALAPPDATA%\fluentim\learn.learn-check に退かし（空から始める）、次を順に確かめる。
#     終わりに置き場を消して退かしたものを戻す（なかったときは消すだけ）。
#
#     1. learn     Notepad で kisha\w\J\J\K\w\n\w\w。Ctrl+J の 2 回目で 2 つ目の候補を選び、
#                  Ctrl+K で確定する。静かな 3 秒の後（と Notepad を閉じたとき）に保存される。
#                  history.tsv に「きしゃ<TAB>その候補」の行があり、input-history.tsv もある。
#     2. dacl      置き場のフォルダーの DACL が保護され（継承しない）、許すのは使う人と
#                  SYSTEM だけ。history.tsv も同じ人たちにだけ開かれている。
#     3. persist   新しい Notepad（別のプロセス）で kisha\w\n。1 つ目の Enter の前の読み戻しが
#                  学んだ候補になる（起動時に読んだ）。
#     4. shared    Edge（別のアプリ）でも kisha\w\n で学んだ候補になる（同じファイルを使う）。
#     5. password  Edge のパスワード欄で kousei\w\E\n\w\w。Edge はこの欄の文脈を
#                  キーボード無効・空の文脈にするので、キーはそのままアプリに届き、候補の窓は
#                  出ない（cand_1 が none）。history.tsv にも input-history.tsv にも こうせい が
#                  入らない（秘密欄では学ばない）。
#                  続けて Edge の textarea で同じキーを打つと こうせい が入る（学習は動いている）。
#
# 結果: すべて通れば learn-check: ok、0。だめなら learn-check: FAIL <理由>、1。
# 環境変数は tsf-check.sh と同じ（FLUENTIM_VM_SSH、FLUENTIM_TSF_WAIT_MS）。打つ先は固定。
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=learn-check
# shellcheck source=tsf-check.sh
. "$HERE/tsf-check.sh"

LEARN='%LOCALAPPDATA%\fluentim\learn'
LEARN_SCP='AppData/Local/fluentim/learn'

field() {
  spike_field "$1" "$tmp/result.txt"
}

cand_name() {
  printf '%s' "$1" | sed 's/ | pid=.*$//'
}

learn_backup() {
  spike_ssh "(if exist \"$LEARN.learn-check\" rmdir /s /q \"$LEARN.learn-check\") & (if exist \"$LEARN\" move /y \"$LEARN\" \"$LEARN.learn-check\" >nul)" >/dev/null
  LEARN_SAVED=1
}

learn_restore() {
  [ "${LEARN_SAVED:-0}" = 1 ] || return 0
  spike_ssh "(if exist \"$LEARN\" rmdir /s /q \"$LEARN\") & (if exist \"$LEARN.learn-check\" move /y \"$LEARN.learn-check\" \"$LEARN\" >nul)" >/dev/null
  LEARN_SAVED=0
}

# learned <ファイル名>: VM のその学習ファイルを $tmp/<ファイル名> に写す（なければ空のファイル）。
learned() {
  rm -f "$tmp/$1"
  scp "${SCP_OPTS[@]}" "$SPIKE_DEST:$LEARN_SCP/$1" "$tmp/$1" </dev/null 2>/dev/null || : >"$tmp/$1"
}

# 学習の置き場の中身（名前と大きさだけ）を出す。
show_learn() {
  spike_ssh "if exist \"$LEARN\" (dir /a /-c \"$LEARN\" | findstr /v /c:\"Volume\") else (echo no $LEARN)" | sed "s/^/$TAG: /"
}

scene_learn() {
  local what="learn on notepad" a b
  tsf_run "$tmp" "$TSF_NAME" notepad 'kisha\w\J\J\K\w\n\w\w'
  a="$(cand_name "$(field cand_1)")"
  b="$(cand_name "$(field cand_2)")"
  [ -n "$a" ] && [ "$a" != none ] || fail "$what: no candidate window ($a)"
  [ -n "$b" ] && [ "$b" != "$a" ] || fail "$what: Ctrl+J did not move from \"$a\""
  case "$(tsf_text "$(field readback)")" in
    *"$b"*) ;;
    *) fail "$what: readback \"$(field readback)\" lacks the chosen \"$b\"" ;;
  esac
  sleep 2
  learned history.tsv
  learned input-history.tsv
  grep -q "^きしゃ	$b	" "$tmp/history.tsv" || show_learn
  grep -q "^きしゃ	$b	" "$tmp/history.tsv" || fail "$what: history.tsv has no きしゃ/$b line ($(wc -l <"$tmp/history.tsv") lines)"
  [ -s "$tmp/input-history.tsv" ] || fail "$what: no input-history.tsv"
  LEARNED="$b"
  echo "$TAG: ok $what (きしゃ -> $b)"
}

# 置き場とその history.tsv の DACL: "<名前>|<保護>|<許す SID、使う人は user>" を 1 行ずつ。
ACL_PS='$me = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$dir = Join-Path $env:LOCALAPPDATA "fluentim\learn"
foreach ($p in @($dir, (Join-Path $dir "history.tsv"))) {
  $a = Get-Acl -LiteralPath $p
  $ids = @($a.Access | ForEach-Object {
    $s = $_.IdentityReference.Translate([Security.Principal.SecurityIdentifier]).Value
    if ($s -eq $me) { "user" } else { $s }
  } | Sort-Object -Unique)
  Write-Output ("{0}|{1}|{2}" -f (Split-Path -Leaf $p), $a.AreAccessRulesProtected, ($ids -join ","))
}'

scene_dacl() {
  local what="dacl" out
  printf '%s\n' "$ACL_PS" >"$tmp/learn-acl.ps1"
  scp "${SCP_OPTS[@]}" "$tmp/learn-acl.ps1" "$SPIKE_DEST:${RDIR//\\//}/learn-acl.ps1" </dev/null || fail "scp of learn-acl.ps1 failed"
  out="$(spike_ssh "powershell -NoProfile -ExecutionPolicy Bypass -File $RDIR\\learn-acl.ps1")"
  spike_ssh "del /q $RDIR\\learn-acl.ps1" >/dev/null
  printf '%s\n' "$out" | sed "s/^/$TAG: /"
  printf '%s\n' "$out" | grep -qx 'learn|True|S-1-5-18,user' || fail "$what: the folder's DACL is not protected to the user and SYSTEM"
  printf '%s\n' "$out" | grep -Eq '^history\.tsv\|(True|False)\|S-1-5-18,user$' || fail "$what: history.tsv is open to others"
  echo "$TAG: ok $what"
}

# scene_converts <打つ先> <名前>: 学んだ候補で変換されること。
scene_converts() {
  local target="$1" what="$2 on $1" one
  tsf_run "$tmp" "$TSF_NAME" "$target" 'kisha\w\n'
  one="$(tsf_text "$(field before_enter_1)")"
  case "$one" in
    *"$LEARNED"*) ;;
    *) fail "$what: before Enter \"$one\" is not the learned \"$LEARNED\"" ;;
  esac
  echo "$TAG: ok $what ($one)"
}

# こうせい が学習のファイルにあるか。
has_kousei() {
  learned history.tsv
  learned input-history.tsv
  grep -q '^こうせい	' "$tmp/history.tsv" "$tmp/input-history.tsv"
}

scene_password() {
  local what="password on edge"
  ! has_kousei || fail "$what: こうせい is learned before typing it"
  tsf_run "$tmp" "$TSF_NAME" edgepw 'kousei\w\E\n\w\w'
  [ "$(field cand_1)" = none ] || fail "$what: a candidate window showed in the password field ($(field cand_1))"
  sleep 2
  ! has_kousei || fail "$what: こうせい typed in a password field was learned"
  echo "$TAG: ok $what (not learned)"
  what="password control on edge"
  tsf_run "$tmp" "$TSF_NAME" edge 'kousei\w\n\w\w'
  sleep 2
  has_kousei || fail "$what: こうせい typed in a textarea was not learned"
  echo "$TAG: ok $what (learned)"
}

learn_main() {
  cd "$HERE/../.." || exit 1
  if [ "$#" -gt 1 ]; then
    echo "usage: learn-check.sh [TSF_WINDOWS_OUTPUT]" >&2
    exit 2
  fi
  tmp="$(mktemp -d)"
  trap 'learn_restore; spike_task_delete; tsf_edge_cleanup; spike_remote_cleanup; rm -rf "$tmp"' EXIT
  trap 'exit 130' INT TERM HUP
  SPIKE_TASK=""
  SPIKE_RDIR=""
  tsf_preflight
  tsf_install "$@"
  learn_backup
  scene_learn
  scene_dacl
  scene_converts notepad persist
  scene_converts edge shared
  scene_password
  echo "$TAG: ok"
}

learn_main "$@"
