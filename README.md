# <picture><source media="(prefers-color-scheme: dark)" srcset="docs/logo/fluentim-mark-dark.svg"><img src="docs/logo/fluentim-mark.svg" alt="" width="48" height="48" align="top"></picture> fluentim

fluentim は、変換キーも確定キーも押さずに日本語を入力するための、暗黙確定型の日本語入力メソッドです。Linux の fcitx5 の addon と、Windows の TSF の文字入力サービスとして動きます。

ローマ字で打ち続けると、打っている途中の文のうち、もう変わらないと判断できた左側の文節から自動で本文に流れていきます（確定します）。迷っている文節は「〔 〕」で囲んで preedit に残し、続きの文脈を見てから決めます。選び直したいときだけ `Ctrl+J` で候補を出します。

fluentim は以前 sekkai という名前でした。

## 特徴

- **確定操作が要らない**: 句点や `Enter` を待たずに、確かな文節から順に流れます。句点を打てば、句点までが次の打鍵で流れます。
- **ローカルの言語モデルで変換**: 変換には [Mitsume](https://github.com/sizumita/mitsume-engine)（mitsume-v1-nano と、それを動かす ggml）を `fluentim.so` に組み込んで使います。推論も記録もすべて手元で行い、打った内容を外部に送りません。
- **手元で学習する**: 確定した結果を手元のファイルに覚え、次からの変換を自分の書き方に寄せます（既定で有効、`learn = off` で止まります）。
- **英単語を混ぜて打てる**: ローマ字として読めない英単語は、切り替えなしで英語のまま入ります。英単語の後に空白なしで日本語を続けても書き分けます（`googletokeiyakusuru` → 「Googleと契約する」）。
- **fcitx5 の標準の表示だけを使う**: 下線つきの preedit と fcitx5 の候補窓だけで動き、独自の窓や色は使いません。
- **設定はテキスト 1 枚**: 普段使う項目は設定アプリ（fluentim の設定）で変えられます。変換で出ない語の[単語登録](docs/configuration.md#単語登録)もできます。中身は `~/.config/fluentim/config.txt` で、細かい項目はエディタで書きます。

## 動作環境

- Linux の fcitx5（Wayland の text-input-v3・text-input-v1、X11 の IM モジュール・XIM）。
- Windows 11・10 の x86_64（TSF。[Windows 版の導入](docs/windows-install.md)）。
- IBus・macOS・Android と、ARM64 の Windows には対応しません。
- AVX2・FMA・F16C のある x86_64 の CPU。
- Nix（flake）でビルドします。Ubuntu 24.04 と Fedora 43 には、Nix なしで入れられるパッケージもあります。

## 入れ方

NixOS では、この flake を input にして、overlay の `fluentim` を fcitx5 の addon に足します。設定アプリも一緒に入ります。

```nix
nixpkgs.overlays = [ fluentim.overlays.default ];
i18n.inputMethod = {
  enable = true;
  type = "fcitx5";
  fcitx5.addons = [ pkgs.fluentim ];
};
```

その後、fcitx5 の入力メソッドの一覧に `fluentim` を足します。`nix profile` で入れる方法を含め、詳しくは[導入](docs/install.md)を見てください。

Nix を使わない Ubuntu 24.04 と Fedora 43 では、[GitHub の Releases](https://github.com/YuSabo90002/fluentim/releases) の deb・rpm のパッケージ（`fluentim_<版>_amd64.deb`・`fluentim-<版>-1.fc43.x86_64.rpm`）を入れます。詳しくは [Linux のパッケージでの導入](docs/linux-packages.md) を見てください。

Windows では、[GitHub の Releases](https://github.com/YuSabo90002/fluentim/releases) からインストーラー（`fluentim-<版>-x64-setup.exe`。0.2.1 までの版は `fluentim-<版>-x64.msi`）をダウンロードして入れます。署名がないので SmartScreen の警告が出ます。詳しくは [Windows 版の導入](docs/windows-install.md) を見てください。

## ドキュメント

| 文書 | 内容 |
|------|------|
| [導入](docs/install.md) | 動作環境・ビルド・NixOS と `nix profile` での入れ方・有効にする手順 |
| [Linux のパッケージでの導入](docs/linux-packages.md) | Ubuntu 24.04 の deb・Fedora 43 の rpm の入手と入れ方・外し方・自分で作る方法 |
| [Windows 版の導入](docs/windows-install.md)・[使い方と設定](docs/windows-usage.md) | インストーラーの入手と入れ方・外し方・学習・知られている制限 |
| [操作マニュアル](docs/manual.md) | 打ち方・preedit の見方・確定・候補の選び直し・直し方・英単語・キーの一覧・困ったとき |
| [設定（config.txt）](docs/configuration.md) | key と値・既定値・読み直しの時機・書き間違えたとき |
| [学習](docs/learning.md) | 覚えること・置き場・覚えない場面・止め方と消し方 |
| [入力ログ](docs/input-log.md) | 手元に残す記録の中身・記録しない場面・止め方と消し方 |
| [評価](docs/evaluation.md) | オフラインの評価コマンド `nix run .#eval` と報告の読み方 |
| [確認手順書](docs/walkthrough.md) | 経路（アプリの種類）ごとに動きを手で確かめる手順と記録欄 |
| [M006](docs/m006-mitsume.md)・[M008](docs/m008-mitsume.md)・[M010](docs/m010-marginal.md) の記録 | Mitsume の採用と判定の較正で測った結果 |

## 出典とライセンス

fluentim 自体のライセンスは fluentim 自身の MIT です（[LICENSE](LICENSE)、Copyright (c) 2026 YuSabo90002）。土台にした上流の MIT の表示（著作権表示・取り込み元・コミット）は、すぐ下の履歴の節に残しています。

### sweet-ime

fluentim は [sweet-ime](https://github.com/frost-1256/sweet-ime)（MIT）のソースを土台にしています。そのコードと名前は M009 までにすべて fluentim のものに置き換え、上流の MIT の表示はこの節にだけ残しています。

- 取り込み元: <https://github.com/frost-1256/sweet-ime>
- コミット: `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）
- ライセンス: MIT（Copyright (c) 2026 Sweet IME contributors）
- 上流の履歴は取り込んでいません。このリポジトリの最初のコミットが、上流 `aff073b` の tree を履歴なしでそのまま持ち、本文に取り込み元の URL・コミット・版を記録しています。

### 英単語の表

- 取得元: <https://wordlist.aspell.net>（SCOWL、size 35、US）から作った `crates/input/src/english_words.txt`（英日の判別に使います）
- 作者: Kevin Atkinson（Copyright 2000-2026）
- ライセンス: SCOWL の許諾条件（著作権表示と許諾文を残せば、使用・複製・変更・配布・販売を許す）。`share/fluentim/licenses/english-words.txt` として出力に入れています。

### Mitsume（mitsume-engine と mitsume-v1-nano）

2026-12-16 の憲章の訂正で、固定版の mitsume-engine（ggml を含む）を IME に組み込んでいます（それまでは評価だけで使っていました）。

- エンジン: <https://github.com/sizumita/mitsume-engine>、rev `07084fafe6afe64b7d0ac4af793977c7281d8c94`（mitsume-core と mitsume-ggml。`fluentim.so` に静的に組み込み）。ライセンス: Apache-2.0。`share/fluentim/licenses/mitsume-engine.txt` に入れています。
- モデル: <https://huggingface.co/sizumita/mitsume-v1-nano>、rev `439969321d08f1a198bb0ce77cb933d98b35bd3f`。ライセンス: Apache-2.0。english.dat を含む 5 つのファイルを変更せずに `share/fluentim/mitsume-v1-nano/` に入れています。出典と扱いを `share/fluentim/licenses/mitsume-v1-nano.txt` に書いています。
- エンジンに入っている単漢字の表（Mozc の `single_kanji.tsv` から）: BSD-3-Clause（Google Inc.）。`share/fluentim/licenses/mitsume-single-kanji.txt` に入れています。
- エンジンに入っている記号の表（Unicode のデータと、Mozc の記号・絵文字の読みから）: Unicode License v3 と BSD-3-Clause（Google Inc.）。`share/fluentim/licenses/mitsume-signs.txt` に入れています。
- ggml: <https://github.com/ggml-org/ggml>（mitsume-engine の `third_party/ggml`、`4b326040f9303c302abf1ab9703261be2286b167`）。ライセンス: MIT（The ggml authors）。`share/fluentim/licenses/ggml.txt` に入れています。

### english.dat（Mitsume の英語ファイル）

- 取得元: 上のモデルと同じ rev の `english.dat`（SHA-256 `53247a324f0baeb0da71999aabc991f364fc407209b1587fc9ab28263114e7e3`）。変更せずに入れています。ライセンス: Apache-2.0（モデルと同じ）。リポジトリには入れていません。
- 中身: 英単語と、文章に出てきた回数、書き方（`github` → `GitHub`）。ほかに、英語とローマ字の綴りの統計があります。語と回数は、mitsume-v1-nano の作者がモデルの学習用の文章（`sizumita/mitsume-v1-dataset`）から数えたものです。
- 使い方: 英単語の後に空白なしで日本語が続くとき、英単語の場所と書き方を決めるのに使います（固定版のエンジンの公開の `convert_keys`。[english-mixing-plan.md](docs/english-mixing-plan.md)）。漢字への変換には使いません。

### Mozc OSS 辞書

- Mitsume の辞書（`lexicon.dict`）は、mitsume-v1-nano の作者が Mozc OSS 辞書（`src/data/dictionary_oss`）と SudachiDict から作ったものです。fluentim は変更せずに入れ、辞書を作りません。
- ライセンス: Mozc の `src/data/dictionary_oss/README.txt` に従います。語彙の大部分は IPAdic（mecab-ipadic-2.7.0-20070801、NAIST の許諾条件、ICOT Free Software の条件を含む）に由来し、沖縄辞書（Public Domain）を含みます。<https://github.com/google/mozc> rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` の `README.txt` を、Mitsume の辞書についての説明を先頭に付けて `share/fluentim/licenses/dictionary-oss.txt` として出力に入れています。

### SudachiDict

- 取得元: <https://github.com/WorksApplications/SudachiDict>（Mitsume の辞書の材料。上の Mozc OSS 辞書と同じく、fluentim は辞書を作りません）
- ライセンス: Apache-2.0（Works Applications Co., Ltd.）。Mitsume の辞書についての説明を先頭に付けて `share/fluentim/licenses/sudachidict.txt` に入れています。

### zenz（入れていません）

前の既定の変換で使っていた zenz のモデル（zenz-v3.1-xsmall・small、Miwa Keita、CC BY-SA 4.0）は、M008 でパッケージから外しました。`eval/baseline/` の zenz の報告は、読むだけの記録として残しています。

### 評価データ

設定アプリ（`fluentim-settings`）は GPUI（<https://github.com/zed-industries/gpui>）と gpui-kit（<https://github.com/longbridge/gpui-kit>）で作っています。どちらも Apache-2.0 です。組み込む crate すべてのライセンス文は、`nix/settings-licenses.nix` が 1 つの文書にまとめ、配布物に入れます。

評価コマンドが使う UD Japanese GSD（CC BY-SA 4.0）・AJIMEE-Bench（CC BY-SA 3.0）・Mozc の回帰テストの TSV（BSD-3）・ITA コーパス（Unlicense）の出典・コミット・ライセンスは [docs/evaluation.md](docs/evaluation.md) の「データの出典とライセンス」にあります。リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv`（CC BY-SA 4.0、先頭に出典と変更を記載）だけです。

### 辞書とモデルの扱い

辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません。Nix のビルドが、rev とハッシュを固定して取得し、生成します。初回のビルドでは、この固定出力の取得に通信が要ります。
