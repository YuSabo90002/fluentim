#!/usr/bin/env bash
# scripts/vm/preflight.sh の確認。VM なしで走る。
#
# 一時ディレクトリに compose ファイルの見本を書き、ssh・ss をスタブに差し替えて（PATH の先頭）、
# 項目がそろっているときは vm-preflight: ok で 0、次のどれか 1 つが欠けると vm-preflight: NG と
# 入れ直しの手順（docs/windows-vm.md への案内つき）を出して 1 になることを確かめる:
#   127.0.0.1:2222:22 がない / USER_PORTS に 22 がない / WinBoat 流の 127.0.0.1::22 だけ /
#   0.0.0.0 でも待ち受けている / 鍵でログインできない / PasswordAuthentication no が効いていない
# どの実行の後も、見本の compose ファイルが 1 バイトも変わっていないこと（読むだけ）も確かめる。
#
# リポジトリのルートから実行する:
#   bash scripts/tests/vm-preflight-test.sh
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PREFLIGHT="$REPO/scripts/vm/preflight.sh"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fluentim-vm-preflight-test.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

# スタブ。振る舞いは STUB_* の環境変数で変える。
mkdir -p "$WORK/bin"
cat >"$WORK/bin/ss" <<'EOF'
#!/usr/bin/env bash
# ss -ltnH 'sport = :2222' の代わり。STUB_SS_LOCALS の空白区切りの各アドレスで 1 行ずつ出す。
for a in ${STUB_SS_LOCALS-127.0.0.1:2222}; do
  printf 'LISTEN 0      4096   %s      0.0.0.0:*\n' "$a"
done
EOF
cat >"$WORK/bin/ssh" <<'EOF'
#!/usr/bin/env bash
# 最後の引数が遠隔のコマンド。exit なら STUB_SSH_LOGIN（ok/fail）で答え、
# type ...sshd_config なら STUB_SSHD_CONFIG のファイルを CRLF で出す。
cmd="${*: -1}"
[ "${STUB_SSH_LOGIN:-ok}" = ok ] || { echo 'Permission denied (publickey).' >&2; exit 255; }
case "$cmd" in
  exit) exit 0 ;;
  *sshd_config*) sed 's/$/\r/' "$STUB_SSHD_CONFIG"; exit 0 ;;
  *) exit 1 ;;
esac
EOF
chmod +x "$WORK/bin/ss" "$WORK/bin/ssh"

# 見本の compose ファイル（WinBoat の形に、固定の項目と USER_PORTS の 22 を足したもの）。
write_compose() {
  # $1 = 出力先, $2 = SSH の ports 項目, $3 = USER_PORTS の値
  cat >"$1" <<EOF
name: winboat
services:
  windows:
    image: ghcr.io/dockur/windows:latest
    container_name: WinBoat
    environment:
      VERSION: "11"
      RAM_SIZE: 4G
      CPU_CORES: "4"
      DISK_SIZE: 64G
      USERNAME: placeholder
      PASSWORD: placeholder
      HOST_PORTS: 7149
      ARGUMENTS: -qmp tcp:0.0.0.0:7149,server,wait=off
      NETWORK: user
      USER_PORTS: "$3"
    cap_add:
      - NET_ADMIN
    privileged: true
    ports:
      - 127.0.0.1::8006/tcp
      - 127.0.0.1::7148/tcp
      - 127.0.0.1::7149/tcp
      - 127.0.0.1::3389/tcp
      - 127.0.0.1::3389/udp
$2
    stop_grace_period: 120s
    restart: on-failure
EOF
}

GOOD_SSHD="$WORK/sshd_config.good"
printf '%s\n' '#PasswordAuthentication yes' 'PasswordAuthentication no' 'Subsystem sftp sftp-server.exe' \
  'Match Group administrators' '       AuthorizedKeysFile __PROGRAMDATA__/ssh/administrators_authorized_keys' >"$GOOD_SSHD"
DEFAULT_SSHD="$WORK/sshd_config.default"
printf '%s\n' '#PasswordAuthentication yes' 'Subsystem sftp sftp-server.exe' \
  'Match Group administrators' '       PasswordAuthentication no' >"$DEFAULT_SSHD"

pass=0
fail=0
check() {
  # $1 = 名前, $2 = 期待する終了コード, $3 = 出力に含むべき固定文字列, 残り = env の割り当て
  local name="$1" want="$2" needle="$3"
  shift 3
  local compose="$WORK/case-$name.yml" out="$WORK/case-$name.out" rc
  local port='      - 127.0.0.1:2222:22' user_ports='7148,22'
  local a
  for a in "$@"; do
    case "$a" in
      PORT=*) port="${a#PORT=}" ;;
      USER_PORTS=*) user_ports="${a#USER_PORTS=}" ;;
    esac
  done
  write_compose "$compose" "$port" "$user_ports"
  local before
  before="$(sha256sum "$compose")"
  set +e
  env PATH="$WORK/bin:$PATH" FLUENTIM_VM_COMPOSE="$compose" FLUENTIM_VM_SSH=stub-vm \
    STUB_SSHD_CONFIG="$GOOD_SSHD" "$@" bash "$PREFLIGHT" >"$out" 2>&1
  rc=$?
  set -e
  local ok=1
  [ "$rc" -eq "$want" ] || { echo "  exit $rc, want $want"; ok=0; }
  grep -qF -- "$needle" "$out" || { echo "  missing: $needle"; ok=0; }
  if [ "$want" -ne 0 ]; then
    grep -q '^vm-preflight: NG' "$out" || { echo "  no NG line"; ok=0; }
    grep -qF 'docs/windows-vm.md' "$out" || { echo "  no re-apply pointer"; ok=0; }
    grep -qx 'vm-preflight: ok' "$out" && { echo "  ok line on failure"; ok=0; }
  else
    [ "$(tail -n1 "$out")" = 'vm-preflight: ok' ] || { echo "  last line is not ok"; ok=0; }
    grep -q '^vm-preflight: NG' "$out" && { echo "  NG line on success"; ok=0; }
  fi
  [ "$(grep -c '^vm-preflight: check ' "$out")" -ge 1 ] || { echo "  no check lines"; ok=0; }
  [ "$(sha256sum "$compose")" = "$before" ] || { echo "  compose file changed"; ok=0; }
  if [ "$ok" -eq 1 ]; then
    echo "PASS $name"
    pass=$((pass + 1))
  else
    echo "FAIL $name"
    sed 's/^/    | /' "$out"
    fail=$((fail + 1))
  fi
}

check all-present 0 'vm-preflight: check sshd-password-auth'
check all-present-quoted-tcp 0 'vm-preflight: ok' 'PORT=      - "127.0.0.1:2222:22/tcp"'
check entry-removed 1 'NG compose の ports に 127.0.0.1:2222:22 がない' 'PORT='
check user-ports-no-22 1 'NG compose の USER_PORTS に 22 がない' 'USER_PORTS=7148'
check user-ports-122-not-22 1 'NG compose の USER_PORTS に 22 がない' 'USER_PORTS=7148,122'
check winboat-style 1 'NG compose の ports に 127.0.0.1:2222:22 がない' 'PORT=      - 127.0.0.1::22/tcp'
check commented-entry 1 'NG compose の ports に 127.0.0.1:2222:22 がない' 'PORT=#      - 127.0.0.1:2222:22'
check listener-any 1 'NG ホストの 2222 番が 127.0.0.1 以外でも待ち受けている' 'STUB_SS_LOCALS=0.0.0.0:2222'
check listener-both 1 'NG ホストの 2222 番が 127.0.0.1 以外でも待ち受けている' 'STUB_SS_LOCALS=127.0.0.1:2222 [::]:2222'
check listener-none 1 'NG ホストの 2222 番で待ち受けていない' 'STUB_SS_LOCALS='
check key-login-fails 1 'NG 鍵だけで ssh stub-vm にログインできない' 'STUB_SSH_LOGIN=fail'
check password-auth-default 1 'NG VM の sshd_config で PasswordAuthentication no が効いていない' "STUB_SSHD_CONFIG=$DEFAULT_SSHD"
check compose-missing 1 'NG compose ファイルがない' "FLUENTIM_VM_COMPOSE=$WORK/no-such.yml"

echo "pass=$pass fail=$fail"
[ "$fail" -eq 0 ]
echo "vm-preflight-test: ALL PASSED"
