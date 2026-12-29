# fluentim の設定（config.txt）

fluentim の設定は `$XDG_CONFIG_HOME/fluentim/config.txt`（既定 `~/.config/fluentim/config.txt`）の 1 ファイルです（自分で足す単語だけは、隣の `words.tsv` に分けています。[単語登録](#単語登録)）。普段使う key は[設定アプリ](#設定アプリ)で変えられます。ほかの key はエディタで書きます。入力メソッドの fluentim はこのファイルを読むだけで、書きません。ファイルがなければ、すべて既定値で動きます。

## 設定アプリ

「fluentim の設定」は、このファイルのうち普段使う key を画面で変え、[単語を登録する](#単語登録)アプリです。

- **開き方（Linux）**：fcitx5 の設定ツールで fluentim の設定ボタンを押すか、アプリの一覧から「fluentim の設定」を開きます。コマンドは `fluentim-settings` です。
- **開き方（Windows）**：タスクバーの「あ」か「A」を右クリックして「fluentim の設定…」を選ぶか、スタートメニューから開きます。
- **変えられる key**：`hold`・`comma`・`edit`・`learn`・`log_exclude`・`log_unknown_apps`。Linux ではほかに `log`・`log_english`・`log_xim`、Windows ではほかに `pending`。
- 変えるとすぐ保存し、次の打鍵から効きます。書き換えるのは変えた key の行だけで、注釈・ほかの key・並びは残します。
- ページの右上のボタンは、そのページの key の行を消して既定値に戻します。
- ファイルが symlink のとき（Home Manager で置いたときなど）と、書けないときは、表示だけになります。元のファイルを書き換えてください。
- 通信はしません。「GitHub を開く」を押すと、ブラウザでこのリポジトリのページを開きます。

## 単語登録

変換で出ない語（新語・人の名前・製品名など）は、設定アプリの「単語登録」で足せます。

- **登録**：読み（ひらがな）と単語を入れて「登録」を押します。次に打つ文字から効き、fcitx5 の再起動は要りません。
- **編集・削除**：一覧の語の右の「編集」「削除」を押します。新しく登録した語が上に出ます。削除は確かめずに、すぐ行います。
- **形容詞**：「形容詞として活用する」を選ぶと、`めろい` → `メロい` の登録 1 つで `メロくて`・`メロかった` なども出ます。読みも単語も「い」で終わる形で入れます。
- **短い読みに注意**：登録した語は強く優先します。`あき` → `亜樹` と登録すると、「秋になる」と打ちたいときも「亜樹になる」になります。人の名前なら、姓と名を続けた読みで登録すると起きにくくなります。
- 読みに使えるのは、ひらがなと「ー」だけです（カタカナで入れると、ひらがなに直します）。32 文字までです。単語は 64 文字までで、改行は入れられません。
- 学習を止めていても（`learn = off`）使います。

登録した語は `$XDG_CONFIG_HOME/fluentim/words.tsv`（既定 `~/.config/fluentim/words.tsv`、Windows は `%APPDATA%\fluentim\words.tsv`）に、1 行に 1 語ずつ入ります。別の PC に移すときは、このファイルを写します。エディタでも書けます。区切りは空白ではなくタブです。

```text
# 読み<タブ>単語。形容詞は、後ろに <タブ>形容詞
ふるえんと	fluentim
めろい	メロい	形容詞
```

- `#` で始まる行と空行は飛ばします。
- 使えない行はその行だけ飛ばし、fcitx5 のログに `fluentim: words.tsv:<行>:` で始まる警告を 1 行出します。設定アプリも、飛ばした行の数を出します。警告に、書いてある語は出ません。
- 同じ読みの語を 2 つ以上登録したときは、`Ctrl+J` で選んだものが先に出るようになります。どれを選んだかは、fluentim を起動し直すと忘れます。

## 書き方

- 1 行に `key = value` を 1 つ書きます。最初の `=` で key と value に分け、前後の空白は除きます。
- `#` から行末までは注釈です。空行は飛ばします。
- 同じ key を 2 回書いたときは、後の行が勝ちます。
- 書かなかった key は既定値になります。

```text
# ~/.config/fluentim/config.txt の例
hold = 1          # 右に 1 文節そろえば流す
stable_k = 3      # 区切りが 3 回の判定を生き延びた文節だけを数える
punct = attach
comma = period    # 「、」「，」までを句点と同じに次の打鍵で流す
```

## いつ効くか

- 保存しただけでは読みません。**保存の後の次の打鍵**で読み直し、その打鍵から新しい値が効きます。fcitx5 の再起動は要りません。
- ファイルを消すと、次の打鍵で既定値に戻ります。
- アプリの入力欄ごとに読み直します。別のアプリに移ったときは、そのアプリでの次の打鍵で読み直します。
- 打っている途中で書き換えても、いまの preedit は流れも消えもしません。次の判定から新しい値が効きます。

## 切り時と表示の key

| key | 値の範囲 | 既定値 | 意味 |
|-----|----------|--------|------|
| `judgment` | `margin`・`marginal` | `margin` | 切り時の判定。`margin` は文節の確信度（1 番目と 2 番目の差、nats）が `threshold_nats` 以上で、右に `hold` 個の文節がそろえば流す。`marginal` は文節ごとの周辺確率を、右の文脈の深さ（0・1・2・3 以上）ごとに較正した閾値と比べて流し、`hold` は使わない。測った結果と既定の判断は [M010 の記録](m010-marginal.md) |
| `threshold_nats` | 有限で 0 以上の数 | `1.0` | 文節の確信度の閾値（nats） |
| `strong_nats` | 有限で 0 以上の数 | `3.0` | 同音異義語の差がこれ以下なら強い同音異義語として保留する（nats） |
| `hold` | 1〜4 の整数 | `3` | 文節を流すのに右に要る入力の文節の数 |
| `homophones` | `true`・`false` | `true` | 保留条件: 同音異義語 |
| `reselected` | `true`・`false` | `true` | 保留条件: 選び直された文節 |
| `disagreement` | `true`・`false` | `true` | 保留条件: 制約あり・なしの不一致 |
| `unknown_word` | `true`・`false` | `true` | 保留条件: 辞書にない語 |
| `punct` | `attach`・`count` | `attach` | 句読点（「、」「。」「，」「．」「？」「！」）の扱い。`attach` は前の文節に付けて一緒に流し、文節として数えない。`count` は 1 つの文節として数える |
| `comma` | `attach`・`period` | `attach` | 読点（「、」「，」）の扱い。`attach` は `punct` のとおり。`period` は句点と同じに扱い、読点までを決めて次の打鍵で流す（`punct = count` より優先する） |
| `stable_k` | 1 以上の整数 | `1` | 区切りの安定 K。流す文節の右の文節のうち、区切りが K 回の判定を生き延びたものだけを数える |
| `edit` | `on`・`off`（`true`・`false` も可） | `off` | 編集モード。`on` にすると、候補表示（`Ctrl+J`）での `BackSpace` で、選んでいる範囲を読みに戻して途中を直せる。`off` では、候補表示の `BackSpace` は `Esc` と同じ。普段の入力の `BackSpace` は、どちらでも最後の 1 音を消す（[操作マニュアル](manual.md#6-直す編集モード)） |
| `pending` | `color`・`bracket` | `color` | Windows 版での保留中の文節の見え方。`color` は「〔 〕」なしの青い文字と点線の下線、`bracket` は「〔 〕」で囲む。Linux 版は fcitx5 が文字しか出せないので、値によらず「〔 〕」で囲む（[Windows 版の使い方](windows-usage.md)） |

既定値は測定で決めた値です（`threshold_nats`・`strong_nats` は `eval/baseline/m008-mitsume-dev-sweep.txt` の格子探索、`judgment` は [M010 の記録](m010-marginal.md)）。変換は組み込みの Mitsume と mitsume-v1-nano だけで、変換器を選ぶ key はありません。

## 学習の key

| key | 値 | 既定値 | 意味 |
|-----|----|--------|------|
| `learn` | `on`・`off`・`true`・`false` | `on` | 確定した結果を手元で覚え、変換に使うか。`off` の間は覚えず、覚えたものも使わない |

覚えること・置き場・覚えない場面・消し方は[学習](learning.md)にあります。覚えない場面は、入力ログの `log_xim`・`log_unknown_apps`・`log_exclude` に従います。

## 入力ログの key

| key | 値 | 既定値 | 意味 |
|-----|----|--------|------|
| `log` | `on`・`off`・`true`・`false` | `off` | 記録するか。既定では記録しない |
| `log_xim` | `on`・`off`・`true`・`false` | `off` | XIM でつながったアプリも記録する |
| `log_unknown_apps` | `on`・`off`・`true`・`false` | `off` | アプリ名が分からない場面も記録する |
| `log_english` | `on`・`off`・`true`・`false` | `off` | 英語の語の表記と打鍵も残す（off は文字数だけ） |
| `log_exclude` | カンマ区切りのアプリ名 | 空 | 既定の除外リストに足すアプリ名 |

記録の中身と記録しない場面は[入力ログ](input-log.md)にあります。

## ログで確かめる

読み直すたびに、fcitx5 のログ（`fcitx5 -rd` の端末）に、効いている値が 1 行出ます。打った文字はログに出ません。

```text
fluentim: config: judgment = margin, threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, learn = on, log = off, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,footclient,…, pending = color, edit = off
```

`log_exclude` には、既定と足した分を合わせた除外リスト全体が出ます。

## 書き間違えたとき

どの場合も IME は落ちず、打った文字は失われません。

- 知らない key は無視し、ログに 1 行出します。例 `fluentim: config.txt:2: 知らない key "foo" を無視しました`
- 値が不正な key は、その key だけ既定値に戻し、ログに 1 行出します。例 `fluentim: config.txt:3: key "hold" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`
- `=` のない行は飛ばし、ログに 1 行出します。
- 読めないファイル（権限がないなど）は既定値で動き、ログに 1 行出します。
- 前の版の `converter` と `zenz_model` は何も変えず、key ごとにログに 1 行出ます（`config.txt:<行>: key "<key>" はもう使われないので無視しました（変換は Mitsume だけです）`）。
