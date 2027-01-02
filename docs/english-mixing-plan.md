# 英単語の後に日本語を続ける打ち方の設計と実装（開発者向け）

英単語の直後に空白なしで日本語を続けたとき（`googletokeiyakusuru` → 「Googleと契約する」）にも、英単語と日本語を書き分けられるようにするための設計と、その実装の記録です。利用者向けの案内ではありません（利用者向けは [manual.md](manual.md) の「7. 英単語を混ぜる」）。2026-12-26 に、所有者が未決の点を決め（下の 2 と 4。原文: 「1a、2b」「1」「2」）、同じ日にブランチ `english-mixing` で実装しました。実装した形は末尾の「実装したもの」にあります。

## 実装する前の動き

- 英単語として切り出すのは、英字の並びの**末尾の 1 語だけ**です（`crates/input/src/english.rs` の `english_word`）。`kyouhatest` は「きょうは」＋ `test` に分かれます。
- 英単語の後に日本語が続くと、並び全体が英語になります。`googletokeiyakusuru` は英字のまま残り、Space を押すと `googletokeiyakusuru ` という 1 語として流れます。
- 英単語かどうかは、ローマ字で読めない字が残るかと、SCOWL の英単語の表で決めています。変換（固定版 Mitsume）は、入力側が決めた英単語の綴りを「そのままの区切り」として受け取り、残りのひらがなだけを変換します（INTENT C9）。
- 固定版のエンジンの、打った文字をそのまま受け取る変換（`Engine::open_keys`）と english.dat は使っていません。english.dat は SCOWL から自前で作って同梱していますが、IME は読みません。

## 調べたこと（2026-12-26）

一時ファイルの試験プログラムで、固定版のエンジン（2eb5023）とモデル（mitsume-v1-nano 439969…）のまま調べました。リポジトリは変えていません。

- **エンジンを変えずにできること**
  - `Engine::open_keys` は、打った文字と、どの文字がどのかなになったか（`romaji::Chunk`）を受け取り、english.dat の英単語と綴りの統計で英語の区間を足した区切りを返します（`crates/mitsume-core/src/english.rs`）。
  - ただし `open_keys` の結果には、日本語のモデルで比べ直す段（`run_three_tier`）を通せません。その段に渡す日本語のモデルが `GgmlRuntime` の非公開の部分にあり、外からその段に渡せる形を組めないためです。最新の upstream（2eb5023 と同じ）にも、打った文字のままの `convert` はありません。
- **この案の分担**
  1. `open_keys` で英単語の場所だけを決める。
  2. その綴りを、今と同じ「そのままの区切り」として `judge_spelled` に渡す。
  3. 残りの日本語は、今と同じ `convert`（日本語のモデルの段を通る）で変換する。
- **比べた結果**（例 48 個。英単語の後に日本語が続く例 28、日本語だけの例 20）

  | 方式 | 正しく分かれた例 | 日本語を英語にしてしまった例 |
  |---|---|---|
  | 今の fluentim | 21/48 | 0/20 |
  | この分担＋公式の english.dat | 43/48 | 0/20 |
  | この分担＋自前の english.dat（SCOWL） | 34/48 | 0/20 |

  - 正しいとしたのは、出てきた英単語の並びが期待どおりだった例です。大文字小文字と漢字の選び方は問いません。
  - 公式の english.dat でも直らなかった例は 5 つです。
    - `kyouhadiscorddehanasu`（discおrd）
    - `youtubedemiru`（ようつべ）
    - `commitsitekudasai`（cおっみつぃ）
    - `reviewwoonegaishimasu`（レヴィエッ）
    - `serverniaccesssuru`（アッcエッッ）
  - 自前の english.dat では、SCOWL の表にない語（google・github・chatgpt・iphone・docker）が崩れました。今より悪くなる例（`bugwonaosu` → bugwonAOS）もありました。
  - 例は筆者が作ったもので、IT の言葉に寄っています。数も少ないです。
- **打鍵ごとに増える時間**：`open_keys` 1 回で p50 0.19 ms、p95 0.5 ms でした。静かなマシンかどうかを確かめず、許可も取らずに測った非公式の数です。
- **公式の english.dat**
  - 固定版のモデル一式に入っているファイルです（SHA-256 `53247a324f0baeb0da71999aabc991f364fc407209b1587fc9ab28263114e7e3`、5.6 MB、Apache-2.0）。
  - 中身は 109,975 語の、出てきた回数と書き方（`github 2050 GitHub Github github`）です。ほかに、英語とローマ字の綴りの統計が入っています。文章そのものは入っていません。
  - 語は、モデルの学習用の文章（`sizumita/mitsume-v1-dataset`：Common Crawl 由来のウェブ文章・日本語版 Wikipedia・国会の議事録など）で数えたものです（`english.rs:112`）。
  - fluentim がすでに配っている `lexicon.dict`・`model.safetensors` と同じ一式・同じライセンスなので、同じ扱いで出どころを書けば足りると考えます。法律の専門家の確認は受けていません。

## 変える所

### 1. 入力側（`crates/input`）

- 英単語の場所を決める部分を、差し替えられる形（trait、仮の名前 `EnglishFinder`）にします。
  - 入力は、打った文字と、合成器がどの文字をどのかなにしたか、です。
  - 出力は、英語の区間（打った文字の位置と綴り）と、その区間が英語だけか日本語とも読めるか（今の `English`・`Both`）です。
- 既定の実装は今の決まり（`english_word`）のままにします。モデルがないとき（テストの mock、モデルを読めなかったとき）は、今と同じに動きます。
- 今は「並びの末尾の 1 語だけ」ですが、これをやめて、並びの中のどの英単語も区間にできるようにします。次の所が、区間がいくつあっても動くように直す対象です。
  - `english_tail`・`english_space`・`period_english`
  - `JudgeTicket::spellings`（今も複数を持てる形です）
- Space・句点・Enter の決まりは変えません。英単語で終わる並びの後の Space は、今と同じに英単語と半角の空白を流します。英単語の後に日本語が続く並びの後の Space は、日本語の後と同じ全角の空白です。
- 打ちかけの表示は、英語の区間は英字、ほかはひらがなです（今と同じ規則を、区間ごとに当てます）。

### 2. `open_keys` を呼ぶ場所

**決めたこと（所有者、2026-12-26、原文「1a」）：案 A。**

- **案 A（採用）：打鍵のたびに、入力を受けるスレッドで呼ぶ。**
  - 英単語の判定を専用に持つ、2 つめの軽い runtime（日本語のモデルの段は使わない）を、入力を受けるスレッドに置きます。
  - 良い点：Space の決まりが今と同じく、打った時点で決まります（判定が戻るのを待たない）。
  - 悪い点：fcitx5 の main loop・TSF のスレッドで推論の一部（Pruner）が走ります。モデルの重み（約 19 MB）の分、メモリも増えます。
  - 推奨する理由：判定が戻る速さによって、同じ打ち方の結果が変わることがないからです。
- **案 B：判定の worker で呼ぶ。** `JudgeTicket` に打った文字を載せ、worker が `open_keys` の後に `judge_spelled` を呼んで、英語の区間を判定の結果と一緒に返します。
  - 良い点：入力を受けるスレッドで推論が走りません。runtime も 1 つで済みます。
  - 悪い点：判定が戻る前に Space を押すと、今の決まりで流れます。速さによって結果が変わります。

### 3. 変換側（`crates/mitsume`）

- 公開の `Engine::open_keys` を呼ぶ関数を足します。エンジンには手を入れません。
- 日本語の部分は、今と同じ `judge_spelled` で変換します（C9 の流れのまま）。
- `docs/m008-mitsume.md` の「`open_keys` は呼ばない（INTENT N2、C9）」と、`ime.rs` の「english.dat は使わない」という記述は、所有者の新しい判断に合わせて書き直します。

### 4. 綴りの書き方

**決めたこと（所有者、2026-12-26、原文「2b」）：english.dat の書き方。**

- **english.dat の書き方（採用）**：`google` は `Google`、`github` は `GitHub` で流します。Meltype の既定と同じです。
  - **決めたこと（所有者、2026-12-26、原文「1」）**：打った綴りに大文字が含まれるとき（`KeyBoard`・`Github`）は、打ったとおりに流します。english.dat の書き方にするのは、全部小文字で打ったときだけです。
  - Ctrl+J の候補には、打ったとおりの綴り（`google`）と、english.dat の他の書き方（`GOOGLE` など）も出します。
  - 今の決まり（「打鍵のとおりの大文字小文字で流す」、`docs/manual.md`・`docs/walkthrough.md`・テスト）は、この判断に合わせて直します。
- **決めたこと（所有者、2026-12-26、原文「2」）**：english.dat の書き方は、ふつうの語にもいつも使います（`meeting` → `Meeting`、`bug` → `Bug`）。english.dat には書き方が出てきた順にしか並んでいないので、固有名詞とふつうの語は見分けません。採らなかった案は 2 つです。1 つは、2 文字目以降に大文字がある語と全部大文字の語だけに english.dat の書き方を使う案。もう 1 つは、いつも打ったとおりにする案です。
- 採らなかった案：打ったとおり（`google` は `google`）。

### 5. english.dat と Nix

- `nix/mitsume.nix` の `modelHashes` に公式の `english.dat` を足し、固定版の他の 4 つのファイルと同じく、内容の決まった取り出し（fixed-output fetch）で取ってきます。
- SCOWL から自前で作る `englishTool`・`englishDat` は外します。
- SCOWL の表（`crates/input/src/english_words.txt`）は、既定の実装（モデルがないとき）のために残します。
- `assets/licenses/` に english.dat の出どころを書き足します。`sudachidict.txt` と同じ形です。
- テストの `FLUENTIM_TEST_MITSUME`（english.dat のない一式）と `FLUENTIM_TEST_MITSUME_IME`（ある一式）の分け方を見直します。
- Windows の MSI は約 3.7 MB 大きくなります（1.9 MB → 5.6 MB）。

### 6. 残った 5 例への手当て

実装の前に、もう少し調べます。

- `commit`・`access`（同じ字が続く綴り `mm`・`ss`）と `review`＋`wo` は、`open_keys` が英語の区間を短く切り、残りにローマ字で読めない字が出る形で崩れます。
  - 手当ての案：「日本語とした部分に読めない英字が残る」結果は採らず、今の決まりに戻します。
- `discord` は、公式の english.dat で `Disc`＋`RD` に割れます。自前の english.dat では正しく出ました。上の手当てで直るかを確かめます。
- `youtube` は日本語（ようつべ）と判定されます。これは、どちらに決めても困らない例として残してよいかもしれません。

## 確かめ方

- workspace のテストと、D-Bus ハーネス（`ALL PASSED`）が通ること。
  - 今の英単語のテスト（`crates/input/tests/english_space.rs` など）は、既定の実装のまま通ること。
  - 新しい実装のテストを足すこと。
- 例の表を増やして（ふだんの文、カタカナ語を英字で打つ例を足して）、正しく分かれる数と、日本語を英語にしてしまう数が、今より悪くならないこと。
  - 評価の基準（`eval/baseline/`）は直さず、測り直しもしません。
- 打鍵ごとの遅れは、静かなマシンで、所有者の許可を取ってから測ること。
- VM の Windows（メモ帳・Edge）と Linux（GNOME Text Editor・mousepad）で、`googletokeiyakusuru`・`githubnipushsuru`・`kyouhatest`・`madearukimasu` を手で打って確かめること。
- 文書：`docs/manual.md` の「7. 英単語を混ぜる」、`docs/walkthrough.md` の英日の判別の表、`docs/m008-mitsume.md`。

## 実装したもの（2026-12-26）

- 入力側：`fluentim_input::EnglishFinder`（trait）と `EnglishSpan`（`crates/input/src/english.rs`）。`InputMachine::set_english_finder` で渡します。
  - `english_spans` が、英字の並びごとに英語の区間をいくつでも返します。`english_tail` はその最後の区間で、並びの終わりまで続くものです。
  - 流す綴りは `english_surface` で決めます（大文字を含めて打てば打ったとおり、全部小文字なら finder の書き方）。
  - 判定が戻る前に流しても、英語の区間はひらがなにせず綴りで流します（`gap_units`）。
  - Ctrl+J の候補には、finder の書き方の次に、打ったとおりの綴りも出します。
- 変換側：`fluentim_mitsume::keys::KeysFinder`（`crates/mitsume/src/keys.rs`）。
  - 日本語のモデル（CharLM）を読まない、1 スレッドの 2 つめの runtime で `open_keys` を呼びます。
  - 同じ並びへの答えは 32 個まで覚えておきます。
  - 次の答えは捨て、入力側の今の決まりに任せます。
    - 1 文字の英単語（切れ端）が出たとき。並びの末尾の打ちかけの子音は数えません。
    - 日本語の部分に、ローマ字で読めない英字が残るとき。
- core：束を開くときに `KeysFinder` も開き（`load_finder`）、各入力欄の入力機械に打鍵の前に渡します。開けなければ、今の決まりだけで動きます。
- Nix：`nix/mitsume.nix` の `englishDatFile`（公式の english.dat、SHA-256 固定）。
  - SCOWL から作る `englishTool` と `englishCount` はやめました。
  - Linux のパッケージと Windows の DLL・MSI の `mitsume-v1-nano` に english.dat を入れます。Windows の DLL は、5 つのファイルの大きさを確かめます。
  - `scripts/check-nix-output.sh` と `scripts/check-windows-tsf.sh` も合わせて直しました。
- テスト：`crates/mitsume/tests/keys.rs`（実物の束を使います）。
- 48 例を組み込んだ形で通した結果：finder なし 21/48、finder あり 43/48。どちらも、日本語だけの 20 例を英語にした例は 0 です。

### 打っている途中の判定で切れる問題の直し（2026-12-26）

- 見つけたこと：PR #21 の形を Windows の VM で打つと、`googletokeiyakusuru` が「郷ｇェと契約する」、`githubnipushsuru` が「ギテゅbにプshする」になりました。Linux でも同じです。
- 原因：単語を打ち終わる前に判定が戻ると（`git` の所で「ぎ」が決まるなど）、`english_spans` が英字の並びをその決まった文節の終わりで切っていました。切れた後ろ（`hubnipush`）だけを finder に聞くので、単語が見つかりません。上の 48 例は判定を挟まずに測ったので、この問題は出ませんでした。
- 直し方：finder がある時は、先に英字の並び全体を聞きます。答えがあればそれを使います。答えを捨てた時（`None`）だけ、今までどおり決まった文節の終わりで切ってから聞き直します。日本語の後に打った英単語（`kyouhatest` の「今日は」と `test`）は、並び全体への答えが `test` だけなので、そのままです。
- テスト：`crates/mitsume/tests/keys.rs` の `judgments_while_typing_do_not_cut_the_english_word`。1 打鍵ごとに実物の判定を挟んで打ち、Enter で流します。直す前の形ではこのテストが落ちます。
- 48 例を、1 打鍵ごとに判定を挟んで Enter で流す形で測り直した結果：
  - 直す前の finder あり：26/48。
  - 直した後の finder あり：43/48。
  - finder なしは、どちらも 21/48。
  - 日本語だけの 20 例を英語にした例は、どれも 0 です。
- 残り：打ち終わりの後に判定が来ないまま、入力欄を移るなどして流す時（`commit_all`）は、前の判定の綴りのまま流れることがあります（`kyouhatest` なら Hatest）。Enter と Space はその時の答えで流します。

### 英単語の場所を `convert_keys` で決める（2027-01-02、issue #52）

- 変えたこと：固定版のエンジンを 07084fa に動かし、`KeysFinder` が `open_keys`（文字のモデルなし）の代わりに `GgmlRuntime::convert_keys`（three-tier の文字のモデルで比べ直す）を呼ぶようにしました。
- 変えなかったこと：
  - 呼ぶのは入力のスレッドです（判断「1a」）。判定のスレッドに移すと、判定が戻る速さで Space の結果が変わります。
  - 2 つ目の runtime も残ります。入力のスレッドが判定を待たないためと、大文字の判定（`word_starts`）が同じ runtime の `open` を使うためです。文字のモデルも読むので、その分メモリは増えます。
  - 書き方は english.dat の先頭のものです（判断「2」）。文字のモデルに書き方も任せると、`meeting`・`browser` が文によって小文字になりました。
- chunks（どの打鍵がどのかなになったか）は、エンジンの `romaji::compose` でなく、fluentim の `Composer` から作ります（`keys::chunks`）。入力機械の読みと同じになり、下の表でも良い結果でした。
- 比べた結果（入力側に渡る前の、英単語の範囲だけの比較）。どれも 07084fa で測りました。
  - 英語：英単語 86 語・前に付く語 3 通り・後に続く語 12 通りの組み合わせから、4 つに 1 つを取った 774 例。
  - 日本語：Mozc の回帰テストと AJIMEE-Bench の読みをローマ字にした 50 打鍵までの 933 例（正解に英字があるものは除く）。

  | 方式 | 範囲が合った例 | 日本語に英単語を見つけた例 |
  |---|---|---|
  | `open_keys`（今まで） | 627/774 | 3/933 |
  | `convert_keys`、chunks はエンジンの表 | 696/774 | 1/933 |
  | `convert_keys`、chunks は `Composer`（採ったもの） | 704/774 | 1/933 |

  - 英語の例は機械で組み合わせたもので、実際の文の分布ではありません。上の 48 例の表は残っていないので、同じ表での比較はできていません。
  - 大文字の表（`crates/mitsume/tests/capital.rs`）と、分けられないと分かっている 3 例は、前と同じ結果でした（47/50）。ただし、表の小文字の行 `tokyonisumu` は「と虚に住む」から「TOKYOに住む」に変わりました。`toukyounisumu` は日本語のままです。
- 左の文脈を渡す形も、文を 1 つ決めて試しました。「新しいアプリを作っています。」で 719、「昨日は友達と出かけました。」で 699 と、良くも悪くもなるので渡していません。
- 残り：
  - 見つけた英単語でも、終わりがかなの途中に来ると使えません（`discord|de` は `dd` が「っ」になる。`python|no`・`test|to` も同じ）。入力機械が打鍵をきれいに切れる所（`clean_cut`）だけを区切りにするためで、前からの制限です。合った 704 例のうち 43 例（前の方式では 627 例のうち 35 例）が当たります。この数には、末尾の `n` が打ちかけになる例は入れていません。
  - 打鍵ごとの遅れは測っていません（静かなマシンと所有者の許可が要ります）。

## してはいけないこと（この案でも変わらない）

- 固定版 mitsume-engine の推論のコードを変えない。別の版（rev）に移るのは所有者が決めたときだけ（2027-01-02 に 07084fa へ）。
- 固定版 mitsume-engine（ggml）以外の推論ライブラリを使わない。IME からネットワークにつながない。
- fcitx5 版を壊さない。
- 秘匿の欄で学習も記録もしない。英単語の流れの記録（入力ログの `surface`・`keys` が null）も今のままにする。
- Meltype（GPL-3.0）のコードや表は持ち込まない。考え方の比較に使っただけです。
