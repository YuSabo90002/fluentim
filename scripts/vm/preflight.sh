#!/usr/bin/env bash
# WinBoat の Windows 11 VM へ鍵だけで SSH（127.0.0.1:2222）できる状態かを、読むだけで確かめる。
#
# 確かめること（順に）:
#   1. compose ファイルがある
#   2. ports に固定の loopback 項目 127.0.0.1:2222:22 がある（WinBoat 流の 127.0.0.1::22 は数えない）
#   3. USER_PORTS に 22 が入っている
#   4. ホストの 2222 番の待ち受けが 127.0.0.1 だけ（0.0.0.0・[::]・* の待ち受けがない）
#   5. 鍵だけで SSH にログインできる（BatchMode、パスワード・キーボード対話を使わない）
#   6. VM の sshd_config で PasswordAuthentication no が効いている
#
# ~/.winboat のファイルを書き換えない・コンテナを作り直さない・秘密を表示しない。
# 失敗したら `vm-preflight: NG <理由>` と入れ直しの手順を出して 1 で終わる。
#
# リポジトリのルートから実行する:
#   bash scripts/vm/preflight.sh
# 環境変数:
#   FLUENTIM_VM_COMPOSE  compose ファイル（既定 $HOME/.winboat/podman-compose.yml）
#   FLUENTIM_VM_SSH      ssh の宛先（既定 fluentim-vm）
set -uo pipefail

COMPOSE="${FLUENTIM_VM_COMPOSE:-$HOME/.winboat/podman-compose.yml}"
DEST="${FLUENTIM_VM_SSH:-fluentim-vm}"
PORT=2222

# ssh・ss がなければ Nix で用意し直して走らせる（一度だけ）。
if ! command -v ssh >/dev/null 2>&1 || ! command -v ss >/dev/null 2>&1; then
  if [ -z "${FLUENTIM_VM_PREFLIGHT_NIX:-}" ] && command -v nix >/dev/null 2>&1; then
    export FLUENTIM_VM_PREFLIGHT_NIX=1
    exec nix shell nixpkgs#openssh nixpkgs#iproute2 --command bash "${BASH_SOURCE[0]}"
  fi
fi

failed=0
ng() {
  echo "vm-preflight: NG $*"
  failed=1
}

reapply() {
  cat <<'EOF'
vm-preflight: 入れ直しの手順（詳しくは docs/windows-vm.md）
  1. WinBoat の設定画面で Apply した・移行した・入れ直したときは、compose ファイルが書き戻されている。
     控えておいた compose ファイルと見比べ、~/.winboat/podman-compose.yml の ports に
     127.0.0.1:2222:22 を、environment に USER_PORTS: "7148,22" を入れ直す。
  2. docs/windows-vm.md の手順どおりにコンテナを作り直し、VM を起動する。
  3. VM の中で sshd が動いていること、C:\ProgramData\ssh\sshd_config に PasswordAuthentication no があることを確かめる。
  4. ~/.ssh/config の Host fluentim-vm（HostName 127.0.0.1・Port 2222・IdentitiesOnly yes）を確かめる。
  5. もう一度 bash scripts/vm/preflight.sh を走らせる。
EOF
}

finish() {
  if [ "$failed" -ne 0 ]; then
    reapply
    exit 1
  fi
  echo "vm-preflight: ok"
  exit 0
}

# 1. compose ファイル
echo "vm-preflight: check compose-file"
if [ ! -r "$COMPOSE" ]; then
  ng "compose ファイルがない: $COMPOSE"
  finish
fi

# 2. 固定の loopback 項目（引用符・/tcp を許す）
echo "vm-preflight: check compose-port"
if ! grep -qE '^[[:space:]]*-[[:space:]]*["'"'"']?127\.0\.0\.1:2222:22(/tcp)?["'"'"']?[[:space:]]*(#.*)?$' "$COMPOSE"; then
  ng "compose の ports に 127.0.0.1:2222:22 がない"
fi

# 3. USER_PORTS に 22（USER_PORTS: "a,b" と - USER_PORTS=a,b の両方）
echo "vm-preflight: check compose-user-ports"
user_ports="$(grep -E '^[[:space:]]*-?[[:space:]]*USER_PORTS[[:space:]]*[:=]' "$COMPOSE" | head -n1 |
  sed -E 's/^[^:=]*USER_PORTS[[:space:]]*[:=][[:space:]]*//; s/[[:space:]]*#.*$//; s/["'"'"' ]//g')"
if ! printf '%s\n' "$user_ports" | tr ',' '\n' | grep -qx '22'; then
  ng "compose の USER_PORTS に 22 がない"
fi

# 4. ホストの待ち受けが 127.0.0.1 だけ
echo "vm-preflight: check listener-loopback"
if ! listeners="$(ss -ltnH "sport = :$PORT" 2>/dev/null)"; then
  ng "ss で待ち受けを読めない"
else
  locals="$(printf '%s\n' "$listeners" | awk 'NF >= 4 { print $4 }')"
  if [ -z "$locals" ]; then
    ng "ホストの $PORT 番で待ち受けていない（VM が止まっているか、ports の項目が効いていない）"
  elif printf '%s\n' "$locals" | grep -qvx "127\.0\.0\.1:$PORT"; then
    ng "ホストの $PORT 番が 127.0.0.1 以外でも待ち受けている"
  fi
fi

SSH_OPTS=(-o BatchMode=yes -o PasswordAuthentication=no -o KbdInteractiveAuthentication=no -o ConnectTimeout=10)

# 5. 鍵だけでのログイン
echo "vm-preflight: check ssh-key-login"
if ! ssh "${SSH_OPTS[@]}" "$DEST" exit </dev/null >/dev/null 2>&1; then
  ng "鍵だけで ssh $DEST にログインできない"
  finish
fi

# 6. パスワード認証の無効（Match より前で最初に効く PasswordAuthentication が no）
echo "vm-preflight: check sshd-password-auth"
if ! config="$(ssh "${SSH_OPTS[@]}" "$DEST" 'type C:\ProgramData\ssh\sshd_config' </dev/null 2>/dev/null)"; then
  ng "VM の sshd_config を読めない"
else
  effective="$(printf '%s\n' "$config" | tr -d '\r' | awk '
    tolower($1) == "match" { exit }
    tolower($1) == "passwordauthentication" { print tolower($2); exit }')"
  if [ "$effective" != "no" ]; then
    ng "VM の sshd_config で PasswordAuthentication no が効いていない"
  fi
fi

finish
