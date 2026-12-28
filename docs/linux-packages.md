# Linux のパッケージ（deb・rpm）での導入

Nix を使わない Linux で、fluentim の fcitx5 の addon を、配布先のパッケージ（deb・rpm）で入れる手順です。Nix で入れるときは[導入](install.md)を見てください。入れた後の使い方は[操作マニュアル](manual.md)にあります。

## 対象

| 配布先 | ファイル | 組んだときの fcitx5 |
|--------|----------|---------------------|
| Ubuntu 24.04 の x86_64 | `fluentim_<版>_amd64.deb` | 5.1.7 |
| Fedora 43 の x86_64 | `fluentim-<版>-1.fc43.x86_64.rpm` | 5.1.13 |

- AVX2・FMA・F16C のある x86_64 の CPU（Nix の版と同じ）。
- 中身は Nix の版と同じです。`fluentim.so`、設定アプリ（`/usr/bin/fluentim-settings`）、fcitx5 の設定、アイコン、モデルと辞書（`/usr/share/fluentim/mitsume-v1-nano`）、ライセンスの文書（`/usr/share/fluentim/licenses`）が入ります。
- 確かめたのは、組んだときと同じ配布先のまっさらなイメージに入れ、画面を使わない D-Bus の確かめ（`crates/fcitx5/tests/dbus_harness.py`）を通したところまでです。画面のある Ubuntu・Fedora の上で、アプリに打ち込んで確かめてはいません。
- ほかの版の Ubuntu・Debian・Fedora には合わせて組んでいません。入っても、fcitx5 の版が違うと読み込めないことがあります。
- パッケージには署名がありません。apt・dnf のリポジトリもありません。ファイルを落として入れます。

## パッケージを手に入れる

[GitHub の Releases](https://github.com/YuSabo90002/fluentim/releases) から、配布先に合うファイルをダウンロードします。Release に SHA256 が書いてあります。次の値が Release の値と同じなら、壊れたり差し替えられたりしていません。

```sh
sha256sum fluentim_<版>_amd64.deb
```

### 自分で作る

この flake から作れます。配布先のディスクイメージを KVM の VM で立て、その中の gcc・glibc・fcitx5 で組みます（`/dev/kvm` が要ります。初回はイメージの分のパッケージを落とします）。

```sh
nix build .#deb-ubuntu2404   # result/fluentim_<版>_amd64.deb
nix build .#rpm-fedora43     # result/fluentim-<版>-1.fc43.x86_64.rpm
```

`.#deb-ubuntu2404-check`・`.#rpm-fedora43-check` は、作ったパッケージをまっさらなイメージに入れて D-Bus の確かめを回します（それぞれ 15 分ほど）。

## 入れる

Ubuntu 24.04：

```sh
sudo apt install ./fluentim_<版>_amd64.deb
```

Fedora 43：

```sh
sudo dnf install ./fluentim-<版>-1.fc43.x86_64.rpm
```

足りない fcitx5 のパッケージも一緒に入ります。fcitx5 を入力メソッドの仕組みとして使う設定（Ubuntu の `im-config`、Fedora の `imsettings` など）は、配布先の手順に従います。

その後、[導入](install.md)の「3. fcitx5 を再起動する」と「4. fluentim を有効にする」と同じにします。ログに出るモデルの場所は `/usr/share/fluentim/mitsume-v1-nano` です。

## 外す

```sh
sudo apt remove fluentim      # Ubuntu
sudo dnf remove fluentim      # Fedora
```

設定・学習・入力ログ（`~/.config/fluentim`・`~/.local/state/fluentim` など。[導入](install.md)の「ファイルの置き場」）は消えません。要らなければ自分で消します。
