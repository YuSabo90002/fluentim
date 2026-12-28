# 検証用 Windows VM への SSH（開発者向け）

Linux から WinBoat の Windows 11 VM に、鍵だけで SSH（`127.0.0.1:2222`）できるようにする手順です。Windows 向けの作業の検証（プローブを VM で動かす・キー入力の経路を試す）に使います。利用者向けの導入手順ではありません。fluentim の Windows 版はまだありません。

VM とその compose ファイルは、この手順に沿って持ち主が手で変えます。スクリプトやエージェントは `~/.winboat` のファイルを書き換えません。手順の中の `<VM のユーザー名>` などは置き換えてください。パスワード・鍵・指紋をこの文書やリポジトリに書かないでください。

## 前提

- WinBoat（dockur/windows、podman）で Windows 11 の VM を作ってあり、compose ファイルが `~/.winboat/podman-compose.yml` にある。
- compose の `NETWORK` は `user`。このときゲストのポートは `USER_PORTS` に入れたものしか外へ出ない。
- WinBoat 流の `127.0.0.1::22`（ホスト側のポートが空）は使わない。コンテナを作り直すたびに podman が別のホストのポートを選ぶため、`127.0.0.1:2222:22` と固定します。

## 1. compose ファイルを控える

```sh
cp ~/.winboat/podman-compose.yml ~/.winboat/podman-compose.yml.orig
```

## 2. compose ファイルに SSH の項目を足す

`~/.winboat/podman-compose.yml` を開き、次の 2 か所を変えます。

`ports` に、短い書き方で固定の loopback の項目を足す（`127.0.0.1` だけで待ち受け、この機械の外には出しません）:

```yaml
    ports:
      - 127.0.0.1::8006/tcp
      # …既にある項目はそのまま…
      - 127.0.0.1:2222:22
```

`environment` の `USER_PORTS` に `22` を足す（既にある `7148` は残す）:

```yaml
      USER_PORTS: "7148,22"
```

変えた compose ファイルを控えとして別に取っておきます（WinBoat が書き戻したときに見比べるため）:

```sh
cp ~/.winboat/podman-compose.yml ~/.winboat/podman-compose.yml.fluentim-ssh
```

## 3. コンテナを作り直す

WinBoat を終了してから、compose ファイルでコンテナを作り直します（ディスクのボリュームは消えません。`-v` は付けないこと）。

(a) 先に rootless podman の uid の対応を確かめます:

```sh
podman unshare cat /proc/self/uid_map
```

`0 1000 1` の 1 行だけ（100000 などの範囲の行がない）なら、podman の pause プロセスが /etc/subuid を読めないシェルから作られています。このまま作り直すと、コンテナが起動と停止を繰り返し、ログ（`podman logs WinBoat`）に `open() "/var/log/nginx/error.log" failed (13: Permission denied)` と `ERROR: Status 1 while: . server.sh` が出ます。直すには:

```sh
podman system migrate
podman unshare cat /proc/self/uid_map
```

2 回目の出力に 100000 などの範囲の行が出ることを確かめてから (b) へ進みます。

(b) WinBoat と同じ provider で作り直します。Nix の WinBoat は、ラッパーが PATH に置く docker-compose を provider にして `podman compose` でコンテナを作ります。WinBoat が作るのと同じコンテナにするため、ここでも docker-compose を使います（Nix でその場だけ用意し、全体には入れません）:

```sh
nix shell nixpkgs#docker-compose -c podman compose -f ~/.winboat/podman-compose.yml down
nix shell nixpkgs#docker-compose -c podman compose -f ~/.winboat/podman-compose.yml up -d
```

nixpkgs の docker-compose の版は WinBoat のラッパーのものと違うことがあります。WinBoat が使っている docker-compose をそのまま使いたいときは、ラッパーの中から探せます:

```sh
grep docker-compose "$(command -v winboat)"
```

`podman compose -f ~/.winboat/podman-compose.yml down` を直接打つと、PATH に docker-compose も podman-compose もない NixOS では `looking up compose provider failed` で落ちます。そのときは上の `nix shell` の形を使ってください。

前に podman-compose でコンテナを作っていたときは、(b) の前にそれを消します:

```sh
nix shell nixpkgs#podman-compose -c podman-compose -f ~/.winboat/podman-compose.yml down
```

その後 WinBoat を開き、VM が起動したことを確かめます。ホストの待ち受けが `127.0.0.1:2222` だけであることは次で見られます:

```sh
ss -ltnH 'sport = :2222'
```

## 4. VM の中で OpenSSH Server を入れる

VM の中で、管理者として PowerShell を開き:

```powershell
Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0
Set-Service sshd -StartupType Automatic
Start-Service sshd
Get-NetFirewallRule -Name OpenSSH-Server-In-TCP | Select-Object Name, Enabled
```

最後の行で `OpenSSH-Server-In-TCP` が `Enabled  True` であることを確かめます。ない場合は作ります:

```powershell
New-NetFirewallRule -Name OpenSSH-Server-In-TCP -DisplayName 'OpenSSH Server (sshd)' -Enabled True -Direction Inbound -Protocol TCP -Action Allow -LocalPort 22
```

既定のシェルは `cmd.exe` のままにします（変えないこと）。

## 5. 鍵を入れる

Linux 側で鍵を作るか、使う鍵を選びます（パスフレーズは ssh-agent で扱います）:

```sh
ssh-keygen -t ed25519 -f ~/.ssh/fluentim-vm -C fluentim-vm
```

ssh-keygen が `Saving key ... Permission denied` で落ちるときは、`~/.ssh` の持ち主が自分になっていません。直してからやり直します:

```sh
sudo chown "$USER":users ~/.ssh && chmod 700 ~/.ssh
```

VM へ写すのは公開鍵 `~/.ssh/fluentim-vm.pub`（1 行）だけです。秘密鍵 `~/.ssh/fluentim-vm` は決して写さないこと。写し方は次のどちらかです:

- クリップボード: Linux で `wl-copy < ~/.ssh/fluentim-vm.pub` を実行し、下のコマンドの `<公開鍵の 1 行>` に貼る。
- WinBoat の共有フォルダー: Linux で `cp ~/.ssh/fluentim-vm.pub ~/` を実行し、VM の中で `\\host.lan\Data\fluentim-vm.pub` として読む（下のコマンド）。

VM のアカウントが Administrators に入っているとき（WinBoat の既定のアカウントはこちら。WinBoat の端末はいつも管理者として開きます）は、`C:\ProgramData\ssh\administrators_authorized_keys` と下の icacls だけを使います。この場合 `%USERPROFILE%\.ssh\authorized_keys` は sshd に読まれないので使いません。管理者として PowerShell で、貼るときは:

```powershell
Add-Content -Path C:\ProgramData\ssh\administrators_authorized_keys -Value '<公開鍵の 1 行>' -Encoding ascii
icacls.exe C:\ProgramData\ssh\administrators_authorized_keys /inheritance:r /grant '*S-1-5-32-544:F' /grant '*S-1-5-18:F'
```

共有フォルダーから読むときは、1 行目を次に替えます（icacls はそのまま）:

```powershell
Get-Content \\host.lan\Data\fluentim-vm.pub | Add-Content -Path C:\ProgramData\ssh\administrators_authorized_keys -Encoding ascii
```

（`S-1-5-32-544` は Administrators、`S-1-5-18` は SYSTEM。日本語版でも名前に頼らず効きます。）

管理者でないアカウントのときだけ、`%USERPROFILE%\.ssh\authorized_keys` に置きます。そのアカウントで PowerShell を開き:

```powershell
New-Item -ItemType Directory -Force -Path $env:USERPROFILE\.ssh | Out-Null
Add-Content -Path $env:USERPROFILE\.ssh\authorized_keys -Value '<公開鍵の 1 行>' -Encoding ascii
```

## 6. パスワード認証を止める

管理者としてメモ帳などで `C:\ProgramData\ssh\sshd_config` を開き、`Match` の行より前（ファイルの前の方）に次の 1 行を、行頭に `#` を付けずに書きます:

```text
PasswordAuthentication no
```

`#PasswordAuthentication yes` のようにコメントになっている行は効きません。sshd は最初に出てきた値を使うので、`Match` より前に別の `PasswordAuthentication yes` があれば消します。保存したら sshd を再起動します:

```powershell
Restart-Service sshd
```

## 7. Linux の ssh の設定に別名を足す

`~/.ssh/config` に:

```text
Host fluentim-vm
    HostName 127.0.0.1
    Port 2222
    User <VM のユーザー名>
    IdentityFile ~/.ssh/fluentim-vm
    IdentitiesOnly yes
```

初めてつなぐときは、VM のホスト鍵を known_hosts に入れる必要があります。`BatchMode=yes` だけでは `Host key verification failed.` で落ちるので、最初の 1 回は次で入れます:

```sh
ssh -o StrictHostKeyChecking=accept-new fluentim-vm exit
```

入れる前に指紋を見比べたいときは、VM の中で次を実行し、ssh が表示する ED25519 の指紋と同じであることを確かめます:

```powershell
ssh-keygen -lf C:\ProgramData\ssh\ssh_host_ed25519_key.pub
```

2 回目からは次が通れば、鍵でログインできています:

```sh
ssh -o BatchMode=yes fluentim-vm exit
```

`scp` の相対パスは VM のユーザーのプロファイルのフォルダーの下になります。検証で使うファイルは、そこの `fluentim-dev\<用途の名前>` に置きます。

## 8. preflight で確かめる

検証を始める前には毎回、リポジトリのルートで:

```sh
bash scripts/vm/preflight.sh
```

compose の項目（`127.0.0.1:2222:22` と `USER_PORTS` の `22`）、ホストの待ち受けが `127.0.0.1` だけであること、鍵だけでのログイン、VM の `PasswordAuthentication no` を読むだけで確かめ、すべて通れば最後に `vm-preflight: ok` を出します。どれかが欠けると `vm-preflight: NG <理由>` と入れ直しの手順を出して止まります。compose ファイルの場所は `FLUENTIM_VM_COMPOSE`、ssh の宛先は `FLUENTIM_VM_SSH`（既定 `fluentim-vm`）で変えられます。

## VM で走らせる検査

preflight が通ったら、どれもリポジトリのルートで走らせます。どれも VM の `%USERPROFILE%\fluentim-dev\` の下に使うファイルを写し、出力は Linux 側の `mktemp -d` の下に受けます。

- `bash scripts/vm/parity-check.sh`: 決まった読みの一覧で、Windows 版と Linux 版の変換候補がバイト単位で同じかを比べる（M001）。
- `bash scripts/vm/typing-spike.sh`: VM のメモ帳に本物のキーで打ち、UI Automation で読み戻す（M001）。
- `bash scripts/vm/core-tests.sh`: `.#core-windows` が作る fluentim-core・fluentim-log・fluentim-paths のテストを VM で走らせる（M002）。学習のフォルダーの DACL、既知フォルダー、モジュールの場所、Windows では入力ログを書かないことを確かめ、すべて通ると `core-tests: ok (<N> executables, <M> tests)` を出す。テストが作るフォルダーは VM の `%TEMP%` の下だけで、終わると消す。
- `bash scripts/vm/tsf-check.sh`: 開発中の文字入力サービス（`.#tsf-windows`）を VM に入れて打つ（M003）。DLL の中身のハッシュごとのフォルダー `C:\Program Files\fluentim-dev\<hash>\` に DLL と辞書・モデルを置き、`regsvr32` で登録し、`rundll32 <dll>,FluentimEnable` で利用者の入力方式に足す。そのあと、その場限りの対話型タスクで自分の開いたメモ帳と Edge（新しいプロファイルで、`data:` のページの textarea）に fluentim を入力方式にして `kyouhaiitenkidesu` と Enter を打ち、UI Automation で読み戻す。読み戻しが日本語（ASCII の英字を含まない）なら `tsf-check: ok`。打つキーは `FLUENTIM_TSF_KEYS`（`\n` は Enter、`\b` は Backspace。ほかの書き方は `tsf-check.sh` の冒頭）、打つ先は `FLUENTIM_TSF_TARGETS`（既定 `notepad edge`）で変えられる。終わると入力方式を前のものに戻す。
- `bash scripts/vm/setup-check.sh <setup.exe>`: GitHub Actions が作ったインストーラーを確かめる（[release.md](release.md)）。開発用の登録を外し、`/VERYSILENT` で入れ、ファイル・COM のキー・TSF のプロファイル・利用者の入力方式の一覧を確かめ、`tsf-check.sh` と同じ打鍵の確認をし、`unins000.exe` で外して、登録と一覧から消えたことを確かめる。記録は VM の `%USERPROFILE%\fluentim-dev\setup\` に残る。
- `bash scripts/vm/edit-check.sh`: 候補の窓・編集モード・オンとオフのキー・config.txt を確かめる（M004）。`tsf-check.sh` と同じく開発用に登録してから、メモ帳と Edge で場面ごとにキーを打つ。候補の窓は UI Automation（AutomationId `IME_Candidate_Window`）で読み、`Ctrl+J`・上矢印・`Esc` で選ぶ候補が動いて消えること、最後の行のクリックで選ぶ候補が変わってアプリが前面のままであること、候補の窓の `BackSpace` で編集モードに入って最初の `Enter` が改行にならないこと、半角/全角・漢字・無変換キーでオンとオフが切り替わること、`%APPDATA%\fluentim\config.txt` に `threshold_nats = 1000` を書くと何も確定しなくなることを確かめる。もとの config.txt は退かして、終わりに戻す。すべて通れば `edit-check: ok`。打つキーの書き方（`\J` は Ctrl+J、`\w` は 2 秒待つ、など）は `tsf-check.sh` の冒頭にある。
- `bash scripts/vm/settings-check.sh`: 開発用に登録し、隣に `fluentim-settings.exe` を置いて、メモ帳に打ってからタスクバーの「あ/A」を右クリックし、メニューから設定アプリが開いて終了コード 0 で閉じることを確かめる。すべて通れば `settings-check: ok`。
- `bash scripts/vm/learn-check.sh`: 学習と秘密の欄の判定を確かめる（M005）。開発用に登録し、学習の置き場 `%LOCALAPPDATA%\fluentim\learn` を `learn.learn-check` に退かして空から始める。メモ帳で `kisha` と打って `Ctrl+J` を 2 回、`Ctrl+K` で 2 番目の候補を確定し、`history.tsv`（scp で写して見る）にその行があること、置き場の DACL が継承しない・使う人と SYSTEM だけであること（`history.tsv` も同じ人たちだけ）、新しいメモ帳と Edge で `kisha` がその候補になることを確かめる。続けて Edge のパスワード欄（`-Target edgepw`、`data:` のページの `<input type=password>`）で `kousei` と打ち、候補の窓が出ず、`こうせい` を覚えないこと、同じキーを Edge の textarea で打つと覚えることを確かめる。終わりに置き場を消して退かしたものを戻す。すべて通れば `learn-check: ok`。

TSF は文字入力サービスを、入力方式を切り替えたセッションの多くのプロセス（explorer・SearchHost など）に読み込みます。読み込まれている DLL と、エンジンが開いている辞書は消せも上書きもできないので、`tsf-check.sh` はビルドごとに別のフォルダーを使い、古いフォルダーは消せるだけ消します（使われなくなってから消える）。VM を再起動すれば残ったものも消せます。

## WinBoat が compose ファイルを書き戻したとき（入れ直し）

WinBoat は設定画面の Apply、移行、入れ直しのときに compose ファイルを書き直し、`ports` と `USER_PORTS` を元に戻すことがあります。preflight が `vm-preflight: NG compose の…` を出したら:

1. 控え（`~/.winboat/podman-compose.yml.fluentim-ssh`）と今の compose ファイルを見比べる（`diff ~/.winboat/podman-compose.yml.fluentim-ssh ~/.winboat/podman-compose.yml`）。
2. WinBoat が他の項目を変えていなければ、ports に `127.0.0.1:2222:22`、`USER_PORTS: "7148,22"` を手で入れ直す。他の項目も変わっていれば、新しいファイルに 2 か所だけ足す（控えで丸ごと上書きしない）。
3. 手順 3 のとおりコンテナを作り直し、新しいファイルを控えとして取り直す。
4. `bash scripts/vm/preflight.sh` が `vm-preflight: ok` を出すことを確かめる。

VM の中の設定（sshd、鍵、`PasswordAuthentication no`）は VM のディスクに残るので、compose を入れ直すだけで戻ります。VM を作り直したときは手順 4〜6 もやり直します。
