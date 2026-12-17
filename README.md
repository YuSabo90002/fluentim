# fluentim

fluentim は、変換キーも確定キーも押さずに日本語を入力するための、暗黙確定型の日本語入力メソッドです。Linux の fcitx5 の addon として動きます。打っている途中の文節のうち、エンジンが十分に確かだと判断した左側の文節を、自動でアプリへ流します（確定します）。

fluentim は以前 sekkai という名前でした。

fluentim は [sweet-ime](https://github.com/frost-1256/sweet-ime)（MIT）のソースを土台にしています。下の「出典とライセンス」を見てください。

## 対象

- Linux の fcitx5 だけを対象にします（Wayland の text-input-v3・text-input-v1 と、X11 の IM モジュール・XIM）。IBus・macOS・Windows・Android には対応しません。
- 推論も記録もすべてローカルで行います。打った内容を外部に送りません。
- 設定とデータは `$XDG_CONFIG_HOME/fluentim`（既定 `~/.config/fluentim`）と `$XDG_DATA_HOME/fluentim`（既定 `~/.local/share/fluentim`）に置きます。入力ログは `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）に置きます（下の「入力ログ」）。sweet-ime の `~/.config/sweet-ime`・`~/.local/share/sweet-ime` は読みも書きもしないので、sweet-ime と並べて入れられます。

## 現在の状態

できること:

- `fluentim` の名前で Nix flake から fcitx5 addon として入れられる（addon 名・入力メソッド名とも `fluentim`）。
- 変換キーも確定キーも押さずに日本語を入れられる暗黙確定。エンジンが確かだと判断した左の文節から自動で流れ、句点の後の次の打鍵で句点までが流れる。preedit は全区間に下線がつき、どの部分も今すべて流したときに確定する表記で出る（判定済みの文節は判定の 1 番目の表記、まだ判定されていない読みはひらがな）。決定の条件を満たさない保留中の文節と、まだ判定されていない読みは「〔 〕」で囲み、続いているものは 1 組の「〔 〕」にまとめる。決定済みで右の文脈を待っている文節と、句点までの部分は囲まずに出し、打ちかけのローマ字は「〕」の後ろに出す。候補表示中と編集モードでも、選んでいる候補と編集中のローマ字の外側を同じきまりで出す（「〔 〕」がそれらをまたぐことはない）。「〔 〕」は表示だけで、本文にも確定ログ（左の文脈）にも入力ログにも入らない。色も独自の窓も使わず、「〔 〕」のほかの印の文字も使わない。この表示を切り替える設定はない。
- 候補表示中: `Ctrl+J`（変換キーも同じ）で先頭の文節の候補を fcitx5 の候補窓に出す。候補窓の下の欄に範囲の読みが出て、その範囲の候補（同じ範囲の別表記）が並ぶ。区切りは左右の矢印で変える（巡回では範囲は変わらない。既定の Mitsume の候補はどれも文節と同じ範囲）。preedit では先頭の文節だけが強調される。`Ctrl+J`・変換で次、上矢印で前の候補（両端で折り返す）、左右で範囲を縮める・伸ばす、`Ctrl+K`・下矢印で承認して流し次の文節へ、文字・数字・Space で選んでいる候補を本文に流して打った文字（Space は全角の空白）を preedit の末尾に入れる、`Enter` で全部流す、`Esc` で `Ctrl+J` の前に戻す。候補表示中の `BackSpace` で選んでいる候補の範囲を編集モードに入れ、その編集モードの `Esc` で候補表示中（選んでいた候補のまま）に戻す。fluentim 独自の窓は作らない。
- 編集モード: 決定済みの文節で終わるとき（句点の後など）の `BackSpace` で、末尾の文節だけを打ったローマ字に戻して直す。左右でカーソルと隣の文節へ移り、文字はカーソルの位置に入る。`Enter` で普段の入力に戻り、`Esc` で `BackSpace` の前に戻し（候補表示中から入ったときは候補表示中に戻る）、`Ctrl+J` で候補を出す。
- 強制確定: 普段の入力中の `Ctrl+K` で先頭の文節をその場で流す。preedit があるときの矢印・`Home`・`End`・`Tab`・`Esc`・クリック・フォーカス移動で全部流してからアプリに渡し、確定ログ（左の文脈）を消す。preedit が空のときは、これらのキーはすべてアプリにそのまま渡る。
- 英日の判別: ローマ字として読み切れない英単語（`test`・`GitHub`・`is` など）の直後の Space で、その左の保留中の文節を句点と同じに決定して流し、続けて英単語を打鍵のとおりの大文字小文字で、後ろに半角の空白（U+0020）を付けて流す。日本語に空白なしで続けた英単語（`kyouhatest`）は、前の読める部分（きょうは）を日本語のまま残し、末尾の英単語だけを一つの文節にする。句点・`Enter` の直前の英単語は空白を付けずに英語のまま流す。大文字で始まることは判別に使わない（大文字小文字は流す文字列を打鍵のとおりに戻すだけ）。英語とも日本語とも読める語（`made`・`kite`・`hello`）は英語の綴りも判定の候補に入れて保留中の文節として残し、右の文脈で英語か日本語かが決まる（後ろの Space は全角で preedit に入れ、英語の綴りに決まったときだけ半角にして流す）。英語の文節の `Ctrl+J` では、候補窓に英語の綴り（打鍵のとおりの大文字小文字）と仮名の候補が並ぶ。半角/全角は IME のオン/オフの切り替えのままで、英日を反転するキーはない。打ち間違いの補正と、判別の直し方の学習はしない。流した英単語と空白は確定ログ（左の文脈）に入る。
- 入力ログ: 流した文節・区切り・選び直し・編集モードの出入り・素通りの BackSpace の回数を、手元の `~/.local/state/fluentim/log/` にだけ日ごとの JSON Lines で残す。パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM・アプリ名が分からない場面では記録しない。config.txt の `log = off` で止まる（下の「入力ログ」）。
- config.txt の設定（下の「設定」）。読点の扱いを `comma = attach|period` で選べる（既定 `attach`）。変換の方式を `converter = mitsume|sweet` で選べる（既定 `mitsume`。`sweet` は前の既定で、その経路を消すまでの一時的なもの）。
- 組み込みの Mitsume: 2026-12-16 の憲章の訂正（固定版の mitsume-engine を ggml ごと「そのまま組み込む」）により、固定した mitsume-engine（mitsume-core と mitsume-ggml、その ggml）を fcitx5 addon に静的に組み込み、mitsume-v1-nano を一緒に入れている。既定の変換器は Mitsume（M008 で、評価が前の既定より悪くないことを確かめてから既定にした、`eval/baseline/m008-default-check.txt`）。`converter = sweet` で前の sweet-engine の辞書と zenz に戻せるが、これはその経路を消すまでの一時的なもの。固定版のほかの推論ライブラリは入れない（`scripts/check-inference-libs.sh`）。
- 対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM。経路ごとの確認の手順は[確認手順書](docs/walkthrough.md)にある。

持たないもの:

- 設定画面はありません（作らない）。sweet-ime の設定画面・更新確認・外部通信の変換・学習・打ち間違いの補正は外してあります。

## ビルドと導入

Nix flake から作ります。

```sh
nix build .#default        # = .#fluentim
```

出力には次が入ります。

- `lib/fcitx5/fluentim.so`、`share/fcitx5/addon/fluentim.conf`、`share/fcitx5/inputmethod/fluentim.conf`
- `share/fluentim/system.dict`（ビルド時に Mozc OSS 辞書と SudachiDict から生成）
- `share/fluentim/zenz-v3.1-xsmall/`（zenz のモデル。Nix の固定出力で取得）
- `share/fluentim/zenz-v3.1-small/`（zenz の small のモデル。xsmall と同じく Nix の固定出力で取得。導入の大きさは 173M 増えます（`nix build .#fluentim` の出力の `share/fluentim/zenz-v3.1-small` を `du -sh` で測った値）。`converter = sweet` のときの既定は xsmall です）
- `share/fluentim/mitsume-v1-nano/`（Mitsume のモデルと辞書。`config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors` を Nix の固定出力で取得して変更せずに入れ、`english.dat` は下の「english.dat」のとおり Nix のビルドで作ります）
- `share/fluentim/licenses/`（Mitsume と ggml の使用許諾の表示 `mitsume-engine.txt`・`mitsume-v1-nano.txt`・`mitsume-single-kanji.txt`・`mitsume-signs.txt`・`ggml.txt` を含む）

CPU の条件: `fluentim.so` に組み込んだ ggml は、ビルドする機械によらず AVX2・FMA・F16C の命令で作ります（`nix/mitsume.nix` の `ggmlBuild.cflags`）。そのため、AVX2・FMA・F16C のある x86_64 の CPU が要ります。

固定版のほかに推論ライブラリが入っていないことは、devShell の中で `bash scripts/check-inference-libs.sh "$(nix build .#fluentim --no-link --print-out-paths)"` で確かめられます（`Cargo.lock` と `.#fluentim` の閉包に candle・onnxruntime・llama・tract がなく、ggml は固定版の mitsume-ggml が作ったものが `fluentim.so` に静的に入っているだけであること）。

NixOS では flake の input にして、fcitx5 の addon に `packages.<system>.fluentim`（または `overlays.default` の `fluentim`）を足し、fcitx5 を再起動して入力メソッド `fluentim` を有効にします。

以前の名前のときから使っていた fcitx5 のプロファイルには、入力メソッド `fluentim` を一度だけ足し直します（`fcitx5-configtool` か `~/.config/fcitx5/profile` の `Name=fluentim`）。以前の名前のフォルダ（設定・データ・入力ログ）は移しも読みもしません。要らなければ自分で消します。

## 設定（config.txt）

設定は `$XDG_CONFIG_HOME/fluentim/config.txt`（既定 `~/.config/fluentim/config.txt`）に `key = value` の形で書きます（`#` から行末は注釈）。key は `threshold_nats`・`strong_nats`・`hold`・`homophones`・`reselected`・`disagreement`・`unknown_word`・`punct`・`comma`・`stable_k`・`converter`・`zenz_model`・`log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude` です（入力ログの 5 つの key は下の「入力ログ」）。保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません。書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 1.0・strong 3.0（Mitsume で dev の分割の格子探索 `eval/baseline/m008-mitsume-dev-sweep.txt` が選んだ値）・保留条件すべて有効・`punct = attach`・`comma = attach`・`converter = mitsume`・`zenz_model = xsmall`）で動きます。`converter` は変換の方式で、`mitsume`（既定。組み込みの Mitsume と mitsume-v1-nano）か `sweet`（前の既定。sweet-engine の辞書と格子を zenz で並べ替える変換。その経路を消すまでの一時的なもの）です。fcitx5 が addon を読み込むときに Mitsume をスレッド数 `min(CPU 数, 8)` で開き（開くだけで、変換はしません）、fcitx5 のログに `fluentim: mitsume-v1-nano loaded from <ディレクトリ> (threads: <数>; english.dat: yes|no)`（見つからなければ `fluentim: mitsume-v1-nano not found`）が 1 行出ます。`sweet` にすると、次の打鍵で読み直したときに system.dict と `zenz_model` の zenz のモデルを読み込み、`fluentim: zenz model <xsmall|small> loaded from <ディレクトリ> (runtime: own, kernel: <名前>; system.dict: <パス>)` が 1 行出ます。読み込み終わるまでは今の変換が続きます。`sweet` のときに `threshold_nats`・`strong_nats` を書かなければ、前の既定の 2.7・1.39 になります。`mitsume` のあいだ `zenz_model` を変えても何も読み込みません。Mitsume には入力の履歴もユーザー辞書も渡さず、打った内容を変換のために保存しません。`comma` は読点（「、」「，」）の扱いで、`attach` は `punct` のとおり（今までの扱い）、`period` は句点と同じに読点までを決定して次の打鍵で流します（`punct = count` と組み合わせても `period` が優先します）。知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります。値の範囲・ログの見え方・zenz の small の選び方は、[確認手順書の「config.txt」の節](docs/walkthrough.md#configtxt)にあります。fluentim は config.txt を読むだけで、書きません。

導入の詳しい手順（NixOS の設定例・`nix profile install`・fcitx5 での有効化）と、経路ごと（text-input-v3・text-input-v1・IM モジュール・XIM）のアプリでの確認の手順は、[確認手順書（docs/walkthrough.md）](docs/walkthrough.md)にあります。

出力の配置は `bash scripts/check-nix-output.sh "$(nix build --no-link --print-out-paths .#default)"` で確かめられます。出典の記録は `bash scripts/check-provenance.sh` で確かめられます。

## 入力ログ

fluentim は、作者が日常で打った結果を後で測るために、入力の事象を手元のディスクにだけ記録します。ログは送りません。リポジトリにも入れません。fluentim 自身はログを読み戻さず、変換や判定に使いません（履歴の学習をしません）。ログの形（下の「1 行の形」）は fluentim 自身が定める形式です。ログを読んで測るときは、この節の形を手がかりにします。

### 置き場とファイル

- 置き場は `$XDG_STATE_HOME/fluentim/log/` です。`XDG_STATE_HOME` が絶対パスでない（ない・空・相対）ときは `$HOME/.local/state/fluentim/log/`、つまり既定は `~/.local/state/fluentim/log/` です。
- 置き場がなければ、最初に記録する事象のときに 0700 のディレクトリとして作ります。日ごとのファイルは 0600 で作ります。
- 既にある置き場か日ごとのファイルがグループ・他人に読める権限なら、書かずに fcitx5 のログ（`fcitx5 -rd` の端末）に `fluentim: 入力ログ:` で始まる警告を 1 回だけ出します。権限は変えません（`chmod 700`・`chmod 600` で直すと次から書きます）。警告には置き場のパスと理由だけが出て、打った内容は出ません。置き場が git のリポジトリの中（祖先に `.git` がある）になるときも書きません。
- ログが書けないとき（ディスクが一杯、権限など）も、入力は止まらず変わりません。
- ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は事象の時刻の地方時の日付で（`TZ` に従う）、日付をまたいで打ち続けても、事象はその時刻の日のファイルに入ります。

### 1 行の形

1 行は 1 つの JSON オブジェクト（UTF-8、改行で終わる）で、1 行を 1 回の追記で書きます。どの行も次のキーを持ちます。

| キー | 意味 |
|------|------|
| `v` | 形式の版（いまは `1`） |
| `t` | 事象の時刻。UTC の Unix 時刻のミリ秒 |
| `ctx` | 入力コンテキストの番号（fcitx5 の開始時刻のミリ秒 × 1000 ＋ その中の通し番号）。同じ値の行は同じ入力欄の事象で、起きた順に並ぶ |
| `kind` | 事象の種類（下の表） |

| `kind` | ほかのキー | 意味 |
|--------|------------|------|
| `boundary` | `cause`（`focus`・`click`・`ime_off`・`enter`・`move`・`gate`） | 入力コンテキストの区切り。フォーカスの移動・クリック・IME のオフ・Enter・移動キーは preedit が空でも記録する。`gate` は記録しない欄から記録する欄に変わったとき |
| `flush` | `surface`・`reading`・`keys`・`chars`・`english`・`forced`・`trigger` | 本文に流した文節（piece）1 つ。`surface` は流した表記、`reading` は読み、`keys` はその読みを作った打鍵、`chars` は `surface` の文字数、`english` は英語の語か、`trigger` は流したきっかけ（`judgment`・`period`・`punct`・`english_space`・`enter`・`move`・`focus`・`click`・`ime_off`・`approve`・`candidate`・`limit`）、`forced` は強制確定か（`judgment`・`period`・`punct`・`english_space` では `false`、ほかのきっかけでは `true`） |
| `reselect` | `before`・`after`・`english` | 判定の 1 番目でない候補を選んで流した（選び直し） |
| `edit` | `action`（`enter`・`end`・`cancel`） | 編集モードに入った・Enter で抜けた・Esc で戻した |
| `backspace` | なし | preedit が空のときにアプリへ素通りした BackSpace 1 回（回数だけで、消えた内容は残らない） |

例（作った中立の文「雨が降る」を打って Enter を押したときの形。時刻と番号は作った値）:

```json
{"v":1,"t":1796000000000,"ctx":1796000000000001,"kind":"flush","surface":"雨が","reading":"あめが","keys":"amega","chars":2,"english":false,"forced":false,"trigger":"judgment"}
{"v":1,"t":1796000000500,"ctx":1796000000000001,"kind":"flush","surface":"降る","reading":"ふる","keys":"furu","chars":2,"english":false,"forced":true,"trigger":"enter"}
{"v":1,"t":1796000000500,"ctx":1796000000000001,"kind":"boundary","cause":"enter"}
{"v":1,"t":1796000001000,"ctx":1796000000000001,"kind":"backspace"}
```

- 表記と打鍵は打ったとおり・流したとおりで、NFC などに正規化しません。
- **打鍵（`keys`）は近似です。** 状態機械は打鍵を文節ごとに分けて持っていないので、流した読みを判定済みの文節の終わりのうち打鍵のきれいな切れ目で piece に分け、piece ごとにその読みを作った打鍵を入れます。切れ目の決まらない文節は次の文節とまとめます。最後の打ちかけのローマ字は次の piece の `keys` と重なることがあります。流しで表の 1 行が切れた後に残った仮名の分は入りません。preedit の中で BackSpace で消した打鍵は残りません（最後に流れた打鍵だけ）。
- preedit に残っている打鍵は、流すまで書きません。IME がオフのときや Ctrl・Alt 付きのキーなど、IME を通らない打鍵は記録しません。
- **英語の語は既定で文字数だけです。** 英語として流した語は `surface`・`reading`・`keys` が `null` で、`chars` と `"english":true` だけが残ります（例 `"surface":null,"reading":null,"keys":null,"chars":5,"english":true`）。英語の綴りを含む選び直しは `before`・`after` が `null` です。config.txt に `log_english = on` を書くと、表記と打鍵も残します。

### 記録しない場面

入力欄（入力コンテキスト）ごとに、次のどれか 1 つに当たれば記録しません。欄の種類・アプリ名・フロントエンドが変わったときに引き直し、記録しない側に変わったら、そのコンテキストのその後の事象は書きません。記録する側に戻ったときは `gate` の区切りを 1 行書き、preedit が一度空になるまでの事象は書きません。

1. config.txt の `log` が `off`。
2. 欄の種類（fcitx5 の capability flags）に `Password`・`Sensitive`・`Terminal`・`Disable` のどれか 1 つでも立っている（パスワード欄・秘匿欄・端末）。
3. XIM のフロントエンドでつながっている（`log_xim = on` で記録する）。
4. アプリ名（fcitx5 の `program()`）が分からない（空）（`log_unknown_apps = on` で記録する）。
5. アプリ名の最後の `/` より後ろが、除外リストの名前のどれかと大文字小文字を区別せずに完全に一致する。

既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）:

- 端末: `foot`・`footclient`・`kitty`・`alacritty`・`wezterm`・`wezterm-gui`・`org.wezfurlong.wezterm`・`konsole`・`org.kde.konsole`・`gnome-terminal`・`gnome-terminal-server`・`org.gnome.terminal`・`org.gnome.console`・`kgx`・`xterm`・`uxterm`・`urxvt`・`rxvt`・`ghostty`・`com.mitchellh.ghostty`・`xfce4-terminal`・`tilix`・`com.gexperts.tilix`・`terminator`・`terminology`・`contour`・`blackbox`・`com.raggesilver.blackbox`・`ptyxis`・`org.gnome.ptyxis`
- パスワード管理ソフト: `keepassxc`・`org.keepassxc.keepassxc`・`keepass`・`keepass2`・`bitwarden`・`1password`・`seahorse`・`org.gnome.seahorse.application`・`kwalletmanager5`・`kwalletmanager`・`enpass`・`proton-pass`

足すときは config.txt に `log_exclude` をカンマ区切りで書きます（前後の空白は除き、空の項目は無視します）。既定に足すだけで、既定は消せません。同じ key を 2 回書くと後の行が勝ちます。

```text
log_exclude = signal, org.example.Notes
```

読み込みのたびに fcitx5 のログに出る設定の 1 行の `log_exclude = …` には、既定と足した分を合わせた除外リスト全体が出ます。アプリ名は Wayland の app_id か実行ファイルの名前です（作者の機の例: `firefox`・`org.gnome.TextEditor`・`Alacritty`・`org.xfce.mousepad`）。

### 入力ログの key

| key | 値 | 既定値 | 意味 |
|-----|----|--------|------|
| `log` | `on`・`off`・`true`・`false` | `on` | 記録するか |
| `log_xim` | `on`・`off`・`true`・`false` | `off` | XIM でつながったアプリも記録する |
| `log_unknown_apps` | `on`・`off`・`true`・`false` | `off` | アプリ名が分からない場面も記録する |
| `log_english` | `on`・`off`・`true`・`false` | `off` | 英語の語の表記と打鍵も残す（off は文字数だけ） |
| `log_exclude` | カンマ区切りのアプリ名 | 空 | 既定の除外リストに足すアプリ名 |

設定の 1 行には `on`/`off` で出ます。不正な値（例 `log = maybe`）は、その key だけ既定値に戻り、fcitx5 のログに 1 行出ます（打った内容は出ません）。

### 止め方

config.txt に `log = off` を書いて保存します。保存の後、どれかのアプリで次のキーを押したときに読み直し、そのキーから記録が止まります（保存してからそのキーまでの間も、どの欄の事象も書きません）。止めても、既存のログは消えも変わりもしません（中身・大きさ・更新時刻・権限のどれも）。`log = on`（または `true`）に戻すと、その日のファイルに追記が続きます。

### 消し方

fluentim はログを自動では消しません。消すときは自分で消します。

```sh
rm ~/.local/state/fluentim/log/2026-11-30.jsonl       # 1 日分を消す
rm -r ~/.local/state/fluentim/log                     # 置き場ごと消す
```

`XDG_STATE_HOME` を設定しているときは `~/.local/state` を `$XDG_STATE_HOME` に読み替えます。消した後も、記録が有効なら次の事象で置き場とその日のファイルを作り直します。

作者の機で記録・記録しない場面・`log = off` を確かめる手順は、[確認手順書の「入力ログ」の節](docs/walkthrough.md#入力ログ)にあります。

## 評価

変換と暗黙確定の判定は、オフラインの評価コマンド `nix run .#eval` で、固定した公開コーパス（UD Japanese GSD・AJIMEE-Bench・Mozc の回帰テスト・ITA コーパス）を使って測れます。コマンド・報告の読み方・基準との比べ方・評価データの出典とライセンスは[評価コマンドの説明（docs/evaluation.md）](docs/evaluation.md)にあります。

## 出典とライセンス

fluentim 自体のライセンスは MIT です（[LICENSE](LICENSE)）。上流の著作権表示を残しています。

### sweet-ime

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

- エンジン: <https://github.com/sizumita/mitsume-engine>、rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`（mitsume-core と mitsume-ggml。`fluentim.so` に静的に組み込み）。ライセンス: Apache-2.0。`share/fluentim/licenses/mitsume-engine.txt` に入れています。
- モデル: <https://huggingface.co/sizumita/mitsume-v1-nano>、rev `439969321d08f1a198bb0ce77cb933d98b35bd3f`。ライセンス: Apache-2.0。4 つのファイルを変更せずに `share/fluentim/mitsume-v1-nano/` に入れています。出典と扱いを `share/fluentim/licenses/mitsume-v1-nano.txt` に書いています。
- エンジンに入っている単漢字の表（Mozc の `single_kanji.tsv` から）: BSD-3-Clause（Google Inc.）。`share/fluentim/licenses/mitsume-single-kanji.txt` に入れています。
- エンジンに入っている記号の表（Unicode のデータから）: Unicode License v3。`share/fluentim/licenses/mitsume-signs.txt` に入れています。
- ggml: <https://github.com/ggml-org/ggml>（mitsume-engine の `third_party/ggml`、`4b326040f9303c302abf1ab9703261be2286b167`）。ライセンス: MIT（The ggml authors）。`share/fluentim/licenses/ggml.txt` に入れています。

### english.dat（Mitsume の英語ファイル）

- 作り方: 固定した mitsume-engine の `mitsume-english` で、Nix のビルドの中で作ります。入力は上の英単語の表の注釈と空行を除いた全語で、どの語にも同じ固定の頻度 `englishCount`（`nix/mitsume.nix`、今は 50）を付けます。辞書は固定した mitsume-v1-nano の `lexicon.dict` です。リポジトリには入れていません。
- IME では使いません。入力中の英語は、今までどおり fluentim の SCOWL による判別で決めます（所有者の判断 C9）。パッケージに同梱するだけです。そのため頻度の値は評価で選んでおらず、IME の動きに影響しません。
- 作り直しと照合: `nix build .#mitsume-english-dat --rebuild` で作り直し、前の出力とバイト単位で同じことを Nix が確かめます。導入したファイルとは `cmp "$(nix build .#mitsume-english-dat --no-link --print-out-paths)/english.dat" <fluentim の出力>/share/fluentim/mitsume-v1-nano/english.dat` で照合します。

### Mozc OSS 辞書

- 取得元: <https://github.com/google/mozc> の `src/data/dictionary_oss`、rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`
- ライセンス: 同じディレクトリの `README.txt` に従います。語彙の大部分は IPAdic（mecab-ipadic-2.7.0-20070801、NAIST の許諾条件、ICOT Free Software の条件を含む）に由来し、沖縄辞書（Public Domain）を含みます。`README.txt` を `share/fluentim/licenses/dictionary-oss.txt` として出力に入れています。

### SudachiDict

- 取得元: <https://github.com/WorksApplications/SudachiDict>（raw 版 `20261015`、small・core・notcore の語彙）
- ライセンス: Apache-2.0（Works Applications Co., Ltd.）。`share/fluentim/licenses/sudachidict.txt` に入れています。

### zenz

- モデル: <https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall>、rev `a728931c8b4867a53ca33d1ff3fe7360b0f15cd5`
- 作者: Miwa Keita
- ライセンス: CC BY-SA 4.0。モデルは変更せずに入れています。`share/fluentim/licenses/zenz.txt` に入れています。
- small のモデル: <https://huggingface.co/Miwa-Keita/zenz-v3.1-small>、rev `344612e331bf3ba752a9bfef6633c93c6b933ebb`
- small の作者・ライセンス: xsmall と同じ（Miwa Keita、CC BY-SA 4.0）。モデルは変更せずに入れています。`share/fluentim/licenses/zenz-small.txt` に入れています。

### 評価データ

評価コマンドが使う UD Japanese GSD（CC BY-SA 4.0）・AJIMEE-Bench（CC BY-SA 3.0）・Mozc の回帰テストの TSV（BSD-3）・ITA コーパス（Unlicense）の出典・コミット・ライセンスは [docs/evaluation.md](docs/evaluation.md) の「データの出典とライセンス」にあります。リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv`（CC BY-SA 4.0、先頭に出典と変更を記載）だけです。

### 辞書とモデルの扱い

辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません。Nix のビルドが、rev とハッシュを固定して取得し、生成します。初回のビルドでは、この固定出力の取得に通信が要ります。
