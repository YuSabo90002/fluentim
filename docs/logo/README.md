# fluentim のロゴ

頭文字の f の横棒を、左へ流れて薄れる波にした形です。確かな文節から左へ流れて確定していく、fluentim の動きを表します。色は青（`#2F7DE1`）です。

| ファイル | 使う場所 |
|---|---|
| `fluentim-mark.svg` | 基本形。明るい背景向け（縦線は `#1D1D1F`） |
| `fluentim-mark-dark.svg` | 基本形。暗い背景向け（縦線は `#F2F2F2`） |
| `fluentim-icon.svg` | アプリのアイコン（青の角丸の地に白） |
| `fluentim-icon-small.svg` | 16・24px のアイコン。線を太くし、波の山を 1 つにした形 |
| `fluentim-mono.svg` | 単色版。`currentColor` で描くので、使う側の文字色になる |
| `fluentim-hiragana.svg`・`fluentim-hiragana-small.svg` | fcitx5 の入力モードのアイコン（オン）。青の札に白い「あ」。小さい版は 16・22・24px 用 |
| `fluentim-alpha.svg`・`fluentim-alpha-small.svg` | fcitx5 の入力モードのアイコン（オフ）。灰色（`#7D838D`）の札に白い「A」 |

## 使っている場所

- README の見出し: `fluentim-mark.svg`・`fluentim-mark-dark.svg`。
- fcitx5 の入力メソッドのアイコン（`Icon=fluentim`）: `fluentim-icon.svg` を `share/icons/hicolor/scalable/apps/fluentim.svg` に、`fluentim-icon-small.svg` を 16・22・24px の場所に入れます（`crates/fcitx5/CMakeLists.txt`）。
- fcitx5 の入力モードのアイコン: エンジンがオンなら `fluentim-hiragana`、オフなら `fluentim-alpha` を返し（`subModeIconImpl`）、トレイにはそれが出ます。置き場所は `fluentim` のアイコンと同じです。字はフォントを使わず、ロゴと同じ丸い線で描いています。
- Windows: `nix/icon-windows.nix` が `fluentim-icon-small.svg`（16〜24px）と `fluentim-icon.svg`（32〜256px）から `fluentim.ico` を作ります。文字入力サービスの DLL と `fluentim-setup.exe` のアイコン（入力方式の一覧に出るもの）と、MSI の「インストールされているアプリ」のアイコンになります。

どれもこのリポジトリのほかのファイルと同じ MIT ライセンスです。
