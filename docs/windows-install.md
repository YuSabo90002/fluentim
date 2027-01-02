# Windows 版の導入

fluentim の Windows 版を、インストーラーで入れる手順と外し方です。Windows 版では、Linux 版と同じく、ローマ字を打つと変換キーなしで確定していきます。`Ctrl+J` の候補の窓での選び直し、英単語を混ぜた入力、config.txt の設定、学習も使えます。使い方は [Windows 版の使い方と設定](windows-usage.md) にあります。

## 対象

- Windows 11 と Windows 10 の x86_64。AVX2・FMA・F16C のある CPU（Linux 版と同じ）。
- 確かめたのは Windows 11（25H2）の検証用 VM の、メモ帳と Microsoft Edge の入力欄です。Windows 10 は確かめていません。
- ARM64 版の Windows には入りません。

## インストーラーを手に入れる

[GitHub の Releases](https://github.com/YuSabo90002/fluentim/releases) からインストーラーをダウンロードします。ファイルの名前は版で違います。

- 0.2.1 まで: `fluentim-<版>-x64.msi`
- 0.2.1 より後: `fluentim-<版>-x64-setup.exe`

この文書は setup.exe で書いています。MSI でも手順は同じで、違うところはその場に書いてあります。

Release には、ファイルの SHA256 も書いてあります。PowerShell で次を実行すると、ダウンロードしたファイルの値が出ます。Release に書いてある値と同じなら、壊れたり差し替えられたりしていません。

```powershell
Get-FileHash .\fluentim-<版>-x64-setup.exe -Algorithm SHA256
```

### 自分で作る

中に入れるファイルは Linux の Nix で作ります（Microsoft の Visual Studio のライセンスへの同意を含むビルドです。[windows-plan.md](windows-plan.md) の「決めたこと」）。

```sh
nix build .#windows-payload
cp -rL result payload
```

できた `payload` とこのリポジトリを Windows に写し、[Inno Setup](https://jrsoftware.org/isinfo.php) 6 でインストーラーにします。

```powershell
ISCC.exe /DAppVersion=<版> "/DPayloadDir=<payload の絶対パス>" installer\fluentim.iss
```

## 入れる

1. ダウンロードした `fluentim-<版>-x64-setup.exe`（0.2.1 までは `fluentim-<版>-x64.msi`）を開きます。
2. インストーラーには署名がないので、ダウンロードしたファイルでは SmartScreen が「Windows によって PC が保護されました」と出します。Release の SHA256 と同じファイル（または自分で作ったファイル）だと確かめたうえで、「詳細情報」→「実行」を選びます。
3. コンピューター全体に入れるので、ユーザー アカウント制御（管理者の確認）が出ます。「はい」を選びます。

前の版が入っていれば、そのまま上から入れます。0.2.1 までの MSI の版は、インストーラーが先に外します。設定と学習は残ります。

入れたファイルは `C:\Program Files\fluentim\<版>`（0.2.1 までの MSI では `C:\Program Files\fluentim`）の下に置かれます。前の版のフォルダーは消えます。使っているアプリがあれば、Windows の再起動のときに消えます。再起動を求められることがあります。開いているアプリは、起動し直すまで前の版の fluentim を使います。

- `fluentim-tsf-<版>.dll`: 文字入力サービス（TSF）。
- `fluentim-setup.exe`: インストーラーが登録に使う補助のプログラム。
- `mitsume-v1-nano\`: 変換の辞書とモデル（Mitsume）。
- `fluentim-settings.exe`: 設定アプリ（スタートメニューの「fluentim の設定」）。
- `licenses\`: fluentim と、設定アプリに組み込んだ crate と、Mitsume のエンジンとモデル・ggml・SCOWL・Mozc の辞書・SudachiDict・Unicode のデータのライセンスと帰属表示。

インストーラーは、入れた人の入力方式の一覧に fluentim を足します。同じ PC のほかの利用者は、「設定」→「時刻と言語」→「言語と地域」→「日本語」の「…」→「言語のオプション」→「キーボードの追加」で fluentim を選びます。

## 使う

1. Windows キーを押しながら Space キーを押し、入力方式の一覧から fluentim を選びます。
2. 入力欄でローマ字を打ちます。もう変わらないと判断できた左側の文節から、変換キーを押さずに本文に確定していきます。迷っている文節は「〔 〕」で囲んで残り、続きを見てから決まります。
3. Enter で残りを確定します（Enter はそのままアプリにも届きます）。

選び直し（`Ctrl+J` の候補の窓）、編集モード、オンとオフのキー、設定（config.txt）は [Windows 版の使い方と設定](windows-usage.md) にあります。キーの対応は Linux 版（[manual.md](manual.md)）と同じ表です。

アプリで入力欄に最初にフォーカスが来たとき、そのアプリの中で辞書とモデルを読み込みます。読み込みが済むまでの間は、打ったキーはそのまま英字としてアプリに届きます。

## 書くもの・つながるもの

- fluentim はネットワークにつながりません。更新の確認もしません。
- Windows 版には入力ログがありません。確定した結果は学習のために `%LOCALAPPDATA%\fluentim\learn` に書きます（パスワード欄・端末・パスワード管理ソフトなどでは覚えません。止め方・消し方は [Windows 版の使い方と設定](windows-usage.md#学習)）。
- インストーラーが書くのは、`C:\Program Files\fluentim` のファイル、COM と TSF の登録（`HKEY_LOCAL_MACHINE`）、入れた人の入力方式の一覧（`HKEY_CURRENT_USER`）だけです。

## 外す

「設定」→「アプリ」→「インストールされているアプリ」で fluentim の「…」→「アンインストール」を選びます。登録と、外した人の入力方式の一覧から fluentim が消えます。そのとき fluentim を読み込んでいるアプリがあれば、そのファイルとフォルダーは Windows の再起動のあとで消えます。外した人のほかの利用者の一覧には、fluentim の項目が残ることがあります。

学習のファイル（`%LOCALAPPDATA%\fluentim\learn`）と config.txt（`%APPDATA%\fluentim`）は、外しても残ります。要らなければフォルダーごと消してください。

## 知られている制限

- 入力方式を fluentim にしたまま使うアプリのそれぞれが、辞書（157 MB、読むだけで共有）とモデル（約 20 MB）を読み込みます。0.1.5 からは、英単語を探すための英単語の一覧（english.dat、5.6 MB）と、英単語の判定に使うモデル（約 20 MB）も、もう 1 組読み込みます。
- 署名がないので、SmartScreen と、会社などで署名のないソフトを止める設定のある PC では入れられないことがあります。
