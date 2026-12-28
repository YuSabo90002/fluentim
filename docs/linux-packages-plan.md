# Linux の deb・rpm パッケージの設計（開発者向け、案）

fcitx5 版 fluentim を、Nix を使わない Linux の利用者にも配るための、deb と rpm のパッケージの設計の案です。利用者向けの案内ではありません（利用者向けは [linux-packages.md](linux-packages.md)）。実装したものは末尾の「実装したもの」にあります。

## 決めたこと

- **所有者、2026-12-28、原文「1a、2a」**
  - 1a：配布先は、まず Ubuntu 24.04（deb）と Fedora 43（rpm）の 2 つ。作り方を固めてから増やす。
  - 2a：この PC の Nix（nixpkgs の `vmTools`）で組み、GitHub の Release に添える。GitHub Actions は使わない。
  - 2a は同じ日に置き換えた：Release のファイルは、同じ Nix の定義のまま GitHub Actions で作る（[release.md](release.md)）。

## 調べたこと（2026-12-28）

- 今の Nix の版の `fluentim.so` が実行時に要るのは `libFcitx5Core.so.7`・`libFcitx5Utils.so.2`・`libstdc++.so.6`・`libgcc_s`・glibc だけです（`readelf -d`）。
- ただし Nix の版は glibc 2.42・gcc 15・fcitx5 5.1.23 で組んでいます。そのまま他の配布先に持っていくと、新しい glibc の記号（gcc 15 と glibc 2.38 以降のヘッダーが出す `__isoc23_*` など）や、新しい fcitx5 の記号を求めて読み込めない見込みです。配布先の glibc・gcc・fcitx5 で組みます。
- nixpkgs の `vmTools` には、Ubuntu 24.04（`ubuntu2404x86_64`）と Fedora 43（`fedora43x86_64`）のディスクイメージがあります。Nix のビルドの中で KVM の VM を立て、その配布先のパッケージを入れて組めます。この PC は `/dev/kvm` が使えます。podman は使いません。
- データの置き場所は CMake の `FLUENTIM_DATADIR` で決まります。パッケージでは `/usr/share/fluentim` にします。
- 大きさ：モデルと辞書を含め、今の Nix の版で 184 MB です。パッケージもほぼ同じになります。

## 案

### 組み方

1. Nix の外側（今と同じ）で、Cargo の依存を集め（`importCargoLock`）、ggml の固定版のソースと Mitsume のバンドル（モデル・english.dat）を用意します。
2. `vmTools.runInLinuxImage` で、配布先のイメージに、組むのに要るパッケージを入れて VM を立てます。
   - Ubuntu 24.04：`build-essential`・`cmake`・`extra-cmake-modules`・`pkg-config`・`libfcitx5core-dev`・`libfcitx5utils-dev`・`fcitx5-modules-dev`・`dpkg-dev`（名前は組むときに確かめます）。
   - Fedora 43：`gcc-c++`・`cmake`・`extra-cmake-modules`・`pkgconf`・`fcitx5-devel`・`rpm-build`。
3. VM の中で、今の `crates/fcitx5/CMakeLists.txt` のまま組みます。
   - Rust のコンパイラ（rustc・cargo）は Nix のものをそのまま使います。VM から Nix の store が見えるためです。配布先の rustc は版が古いことがあり（2024 年版の Rust には 1.85 以上が要る）、使いません。
   - C と C++（fcitx5 との繋ぎ、ggml）は、配布先の gcc で組みます。
   - ggml の CMake は `-march=native` を付けます（`GGML_NATIVE`。固定版のエンジンは変えません）。そのままでは、組んだ PC の CPU でしか動かないものになります。Nix の版と同じに、`-march=native` を外して `-mavx -mavx2 -mfma -mf16c` を付ける、薄い包みのコンパイラを `CC`・`CXX` にします。
   - 置き場所：接頭辞は `/usr` にし、データは `/usr/share/fluentim` に置きます。addon の置き場所は配布先の fcitx5 に合わせます（Ubuntu は `/usr/lib/x86_64-linux-gnu/fcitx5`、Fedora は `/usr/lib64/fcitx5`）。
4. VM の中でパッケージにまとめます。deb は `dpkg-deb`、rpm は `rpmbuild` を使います。

### パッケージの中身

- `fluentim.so`、fcitx5 の addon と入力方式の設定、アイコン（今の Nix の版と同じもの）。
- `/usr/share/fluentim/mitsume-v1-nano/`：モデル・辞書・english.dat。
- `/usr/share/fluentim/licenses/`：今の Nix の版と同じライセンスの文書。加えて、`/usr/share/doc/fluentim/copyright`（deb）、`%license`（rpm）。
- 依存：配布先の fcitx5 の本体とライブラリ。
- 名前：`fluentim_<版>_amd64.deb`、`fluentim-<版>-1.fc43.x86_64.rpm`。版は Cargo.toml の版です。

### 確かめ方

- 組んだあと、まっさらな同じイメージの VM に、パッケージだけを入れます（`apt install ./…deb`、`dnf install ./…rpm`）。
- そこで、入ったファイルの一覧と `ldd` の結果を確かめます。
- そのうえで、今の D-Bus ハーネス（`crates/fcitx5/tests/dbus_harness.py`）を、入れた fcitx5 と `/usr` の fluentim に向けて回します。ハーネスは画面を使いません（notificationitem と classicui を切って fcitx5 を動かします）。全部通ること（ALL PASSED）を目標にします。
- 実際の画面のある Ubuntu・Fedora では、まだ確かめません。手元にないためです。

### 出し方

- 次の版（たとえば 0.2.1）から、Release に MSI と一緒に deb と rpm を添えます。SHA256 を Release の文に書きます。
- 署名はしません。apt や dnf のリポジトリも作りません（ファイルを落として入れる形）。
- `docs/` に、Linux のパッケージの入れ方の文書を足します。

## 分からないこと（作りながら確かめる）

- vmTools の VM の中で、Nix の rustc と cargo が配布先の gcc と組み合わさって動くか。
- 配布先の fcitx5 の版（Ubuntu 24.04 は 5.1 系の古め）で、今の C++ の繋ぎ（`subModeIconImpl` など）が組めるか。組めなければ、版で分ける書き方が要ります。
- vmTools の VM で、ハーネスに要る D-Bus と fcitx5 が動くか。動かなければ、ファイルの一覧・`ldd`・fcitx5 が addon を読み込むことの確かめに留めます。
- 組むのにかかる時間とディスク（イメージは 1 回だけ落とします）。

## 実装したもの（2026-12-28）

- `nix/linux-packages.nix`、flake の `deb-ubuntu2404`・`rpm-fedora43`（パッケージ）と `deb-ubuntu2404-check`・`rpm-fedora43-check`（確かめ）。
- 上の「分からないこと」の答え：
  - Nix の rustc 1.95.0 と、配布先の gcc（Ubuntu 13.3.0、Fedora 15.2.1）・cmake（3.28.3、3.31.6）の組み合わせで、そのまま組めました。
  - 配布先の fcitx5（Ubuntu 5.1.7、Fedora 5.1.13）で、今の C++ の繋ぎがそのまま組めました。版で分ける書き方は要りませんでした。
  - vmTools の VM の中で、D-Bus のハーネスがそのまま動きました。どちらも ALL PASSED です。ハーネスは `<pkg>/lib/fcitx5` を見るので、確かめの VM の中だけ `/usr/lib/fcitx5` を配布先の addon の置き場へのリンクにしています。
  - 時間：イメージを落とすのは初回だけです。組むのは 1 つ 5 分ほど、確かめは 1 つ 20 分ほどです。
- 依存：
  - deb は `dpkg-shlibdeps` が出したもの（`libc6 (>= 2.39)`・`libfcitx5core7 (>= 5.1.7)`・`libfcitx5utils2 (>= 5.1.7)`・`libgcc-s1`・`libstdc++6 (>= 13.1)`）に、`fcitx5` を足しています。
  - rpm は rpmbuild が自動で付けるライブラリの依存に、`fcitx5` を足しています。
- 大きさ：deb 52 MB、rpm 62 MB（モデルと辞書を含む）。`fluentim.so` は strip しています。
- vmTools で詰まったところ：
  - この flake の nixpkgs では、`diskImageFormat` を指定しないと評価で止まります。
  - Ubuntu の確かめのイメージでは、`dbus` の postinst が `update-rc.d` を求めるので、`init-system-helpers` を足しています。
  - Fedora では、cmake の条件付きの依存（`cmake-rpm-macros`）を vmTools が辿らないので、名前を足しています。
- まだしていないこと：画面のある Ubuntu・Fedora での手の確かめ。Release に添えるのは次の版からです。
