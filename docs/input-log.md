# fluentim の入力ログ

fluentim は、日常で打った結果を後で測るために、入力の事象を手元のディスクにだけ記録できます。**既定では記録しません。** 記録するときは config.txt に `log = on` と書きます（「始め方と止め方」）。ログは送りません。リポジトリにも入れません。fluentim 自身はログを読み戻さず、変換や判定に使いません。手元の学習は入力ログとは別の置き場（`$XDG_STATE_HOME/fluentim/learn/`）に覚えるもので、`log = off`（既定）でも止まりません。学習も手元の PC の中だけで行い、外へは何も送りません（[学習](learning.md)）。ログの形（「1 行の形」）は fluentim 自身が定める形式です。ログを読んで測るときは、この文書の形を手がかりにします。

## 置き場とファイル

- 置き場は `$XDG_STATE_HOME/fluentim/log/` です。`XDG_STATE_HOME` が絶対パスでない（ない・空・相対）ときは `$HOME/.local/state/fluentim/log/`、つまり既定は `~/.local/state/fluentim/log/` です。
- 置き場がなければ、最初に記録する事象のときに 0700 のディレクトリとして作ります。日ごとのファイルは 0600 で作ります。
- 既にある置き場か日ごとのファイルがグループ・他人に読める権限なら、書かずに fcitx5 のログ（`fcitx5 -rd` の端末）に `fluentim: 入力ログ:` で始まる警告を 1 回だけ出します。権限は変えません（`chmod 700`・`chmod 600` で直すと次から書きます）。警告には置き場のパスと理由だけが出て、打った内容は出ません。置き場が git のリポジトリの中（祖先に `.git` がある）になるときも書きません。
- ログが書けないとき（ディスクが一杯、権限など）も、入力は止まらず変わりません。
- ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は事象の時刻の地方時の日付で（`TZ` に従う）、日付をまたいで打ち続けても、事象はその時刻の日のファイルに入ります。

## 1 行の形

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
- **打鍵（`keys`）は近似です。** 状態機械は打鍵を文節ごとに分けて持っていないので、流した読みを判定済みの文節の終わりのうち打鍵のきれいな切れ目で piece に分け、piece ごとにその読みを作った打鍵を入れます。切れ目の決まらない文節は次の文節とまとめます。最後の打ちかけのローマ字は次の piece の `keys` と重なることがあります。流しで表の 1 行が切れた後に残った仮名の分は入りません。preedit の中で BackSpace で消した打鍵は残りません（最後に流れた打鍵だけ）。編集モードで読みとして直した文節の打鍵は、1 文字に 1 まとまりの形に書き直したもの（「し」は `si`、「ん」は `nn`、「っ」は `xtu`）で、打ったとおりではありません。BackSpace で「っ」の後ろを消したときも、残った「っ」は `xtu` になります。
- preedit に残っている打鍵は、流すまで書きません。IME がオフのときや Ctrl・Alt 付きのキーなど、IME を通らない打鍵は記録しません。
- **英語の語は既定で文字数だけです。** 英語として流した語は `surface`・`reading`・`keys` が `null` で、`chars` と `"english":true` だけが残ります（例 `"surface":null,"reading":null,"keys":null,"chars":5,"english":true`）。英語の綴りを含む選び直しは `before`・`after` が `null` です。config.txt に `log_english = on` を書くと、表記と打鍵も残します。

## 記録しない場面

入力欄（入力コンテキスト）ごとに、次のどれか 1 つに当たれば記録しません。欄の種類・アプリ名・フロントエンドが変わったときに引き直し、記録しない側に変わったら、そのコンテキストのその後の事象は書きません。記録する側に戻ったときは `gate` の区切りを 1 行書き、preedit が一度空になるまでの事象は書きません。

1. config.txt の `log` が `off`。
2. 欄の種類（fcitx5 の capability flags）に `Password`・`Sensitive`・`Terminal`・`Disable` のどれか 1 つでも立っている（パスワード欄・秘匿欄・端末）。
3. XIM のフロントエンドでつながっている（`log_xim = on` で記録する）。
4. アプリ名（fcitx5 の `program()`）が分からない（空）（`log_unknown_apps = on` で記録する）。
5. アプリ名の最後の `/`（か `\`）より後ろが、除外リストの名前のどれかと大文字小文字を区別せずに完全に一致する。末尾の `.exe` はどちらからも外して比べる。

既定の除外リスト（`crates/core/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）:

- 端末: `foot`・`footclient`・`kitty`・`alacritty`・`wezterm`・`wezterm-gui`・`org.wezfurlong.wezterm`・`konsole`・`org.kde.konsole`・`gnome-terminal`・`gnome-terminal-server`・`org.gnome.terminal`・`org.gnome.console`・`kgx`・`xterm`・`uxterm`・`urxvt`・`rxvt`・`ghostty`・`com.mitchellh.ghostty`・`xfce4-terminal`・`tilix`・`com.gexperts.tilix`・`terminator`・`terminology`・`contour`・`blackbox`・`com.raggesilver.blackbox`・`ptyxis`・`org.gnome.ptyxis`
- パスワード管理ソフト: `keepassxc`・`org.keepassxc.keepassxc`・`keepass`・`keepass2`・`bitwarden`・`1password`・`seahorse`・`org.gnome.seahorse.application`・`kwalletmanager5`・`kwalletmanager`・`enpass`・`proton-pass`
- Windows の端末とコンソール（exe の名前。`.exe` を除いて比べる）: `windowsterminal`・`wt`・`openconsole`・`conhost`・`cmd`・`powershell`・`powershell_ise`・`pwsh`・`mintty`・`putty`・`conemu`・`conemu64`・`cmder`・`tabby`・`mobaxterm`・`ttermpro`・`securecrt`
- Windows のパスワード管理ソフトと資格情報の入力: `dashlane`・`nordpass`・`roboform`・`lastpass`・`keeperpasswordmanager`・`pwsafe`・`credentialuibroker`

足すときは config.txt に `log_exclude` をカンマ区切りで書きます（前後の空白は除き、空の項目は無視します）。既定に足すだけで、既定は消せません。同じ key を 2 回書くと後の行が勝ちます。

```text
log_exclude = signal, org.example.Notes
```

読み込みのたびに fcitx5 のログに出る設定の 1 行の `log_exclude = …` には、既定と足した分を合わせた除外リスト全体が出ます。アプリ名は Wayland の app_id か実行ファイルの名前です（作者の機の例: `firefox`・`org.gnome.TextEditor`・`Alacritty`・`org.xfce.mousepad`）。

## 入力ログの key

| key | 値 | 既定値 | 意味 |
|-----|----|--------|------|
| `log` | `on`・`off`・`true`・`false` | `off` | 記録するか。既定では記録しない |
| `log_xim` | `on`・`off`・`true`・`false` | `off` | XIM でつながったアプリも記録する |
| `log_unknown_apps` | `on`・`off`・`true`・`false` | `off` | アプリ名が分からない場面も記録する |
| `log_english` | `on`・`off`・`true`・`false` | `off` | 英語の語の表記と打鍵も残す（off は文字数だけ） |
| `log_exclude` | カンマ区切りのアプリ名 | 空 | 既定の除外リストに足すアプリ名 |

設定の 1 行には `on`/`off` で出ます。不正な値（例 `log = maybe`）は、その key だけ既定値に戻り、fcitx5 のログに 1 行出ます（打った内容は出ません）。

## 始め方と止め方

記録を始めるときは、config.txt に `log = on`（または `true`）を書いて保存します。保存の後の次のキーから記録します。

止めるときは、`log = off` を書くか、`log` の行を消して保存します。保存の後、どれかのアプリで次のキーを押したときに読み直し、そのキーから記録が止まります（保存してからそのキーまでの間も、どの欄の事象も書きません）。止めても、既存のログは消えも変わりもしません（中身・大きさ・更新時刻・権限のどれも）。`log = on`（または `true`）に戻すと、その日のファイルに追記が続きます。

## 消し方

fluentim はログを自動では消しません。消すときは自分で消します。

```sh
rm ~/.local/state/fluentim/log/2026-11-30.jsonl       # 1 日分を消す
rm -r ~/.local/state/fluentim/log                     # 置き場ごと消す
```

`XDG_STATE_HOME` を設定しているときは `~/.local/state` を `$XDG_STATE_HOME` に読み替えます。消した後も、記録が有効なら次の事象で置き場とその日のファイルを作り直します。

作者の機で記録・記録しない場面・`log = off` を確かめる手順は、[確認手順書の「入力ログ」の節](walkthrough.md#入力ログ)にあります。
