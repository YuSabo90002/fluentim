#!/usr/bin/env bash
# タスクバーの「あ/A」を右クリックしたメニューから設定アプリが開くことを VM で確かめる。
#
#   bash scripts/vm/settings-check.sh [.#windows-payload の出力。既定は nix build で作る] [画面を残すディレクトリ]
#
# tsf-check.sh と同じく開発用に DLL を登録し、隣に fluentim-settings.exe を置く。メモ帳を fluentim で開き、
# メニューの項目を選び、その場所の設定アプリが窓を出して終了コード 0 で閉じれば settings-check: ok。
set -uo pipefail
TAG=settings-check
# shellcheck source=tsf-check.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/tsf-check.sh"

cd "$HERE/../.." || exit 1
tmp="$(mktemp -d)"
tsf_traps
tsf_preflight
payload="${1:-$(nix build --no-link --print-out-paths .#windows-payload)}" || fail "nix build failed"
# tsf_install は bin/ の下を見る。
mkdir "$tmp/out" && ln -s "$payload/app" "$tmp/out/bin"
tsf_install "$tmp/out"
dir="$INSTALL\\${TSF_NAME#fluentim-tsf-}"
dir="${dir%.dll}"
scp "${SCP_OPTS[@]}" "$payload/app/fluentim-settings.exe" "$SPIKE_DEST:$STAGE_SCP/fluentim-settings.exe" </dev/null || fail "scp of the settings app failed"
out="$(spike_ssh "move /y $STAGE\\fluentim-settings.exe \"$dir\\fluentim-settings.exe\" >nul && echo moved")"
printf '%s\n' "$out" | grep -qx moved || fail "move of the settings app failed: $out"
tsf_run "$tmp" "$TSF_NAME" notepad 'kyou\w\X'
if [ -n "${2:-}" ]; then
  mkdir -p "$2" && scp "${SCP_OPTS[@]}" "$SPIKE_DEST:${RDIR//\\//}/screen-*.png" "$2/" </dev/null
fi
got="$(spike_field settings_app "$tmp/result.txt")"
[ "$got" = "fluentim の設定 | $dir\\fluentim-settings.exe | exit 0" ] || fail "settings_app: $got"
echo "$TAG: ok"
