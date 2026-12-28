# 大文字で始めた打鍵を英語にする設計（開発者向け、案）

大文字（Shift を押した英字）で打ち始めた所を英語として扱い、後ろに続く日本語は日本語に戻すための設計と、その実装の記録です。利用者向けの案内ではありません（利用者向けは [manual.md](manual.md) の「7. 英単語を混ぜる」）。2026-12-28 に、所有者が案を承認し（原文「この案で capital-english ブランチを作って始める」）、同じ日にブランチ `capital-english` で実装しました。実装した形は末尾の「実装したもの」にあります。

## 決めたこと

- **所有者、2026-12-28、原文「2」**：「Meltype のように『大文字で始めたら英語』に寄せる」を選びました。
  - 選ばなかった案は 2 つです。1 つは「ローマ字にならずに残った大文字 1 文字だけを英字の 1 語にする」案（`Kyouha` は日本語のまま）。もう 1 つは、何も作らず `docs/manual.md` に読みで打つやり方を書くだけの案です。
  - この判断で、今の決まり「大文字で始めても日本語として読めれば日本語（`Kyouha`）」（`docs/manual.md`・`docs/walkthrough.md`）をやめます。

## きっかけ

`MサイズのTシャツ` を `MsaizunoTshatsu` と打つと、`mサイズnoTシャツ` になります（2026-12-28、固定版のモデルで確かめました）。理由は 3 つです。

- 英単語の一覧は 1 文字を語として扱いません。
- 英語かどうかを決めるとき、大文字小文字を見ません（`crates/input/src/english.rs` の `classify`）。
- `Ms` が `MS`、`noT` が `not` と読まれました。

読みで打つと（`emusaizunothi-shatsu`）、今でも `MサイズのTシャツ` になります。

## Meltype の動き（調べたこと、2026-12-28）

Meltype v1.7.1 の公開ソースのテストと説明書を読みました。Meltype は GPL-3.0 なので、コードと表は持ち込みません。下は、テストの期待値から読み取った動きだけです。手元の Meltype を動かして確かめてはいません。

| 打鍵 | 結果 | 読み取れる決まり |
|---|---|---|
| `I`・`W`・`kaW` | I・W・かW | 大文字は 1 文字でも英語 |
| `Tokyo`・`Takahashi`・`Satoshi` | 英字のまま | 大文字で始めた語は英語（小文字の `takahashi` は たかはし） |
| `Tanakaga`・`Tokyonisumu`・`Anisiyouka` | Tanakaが・Tokyoにすむ・Aにしようか | 大文字で始めた語の後の助詞から日本語 |
| `AInituite`・`OKdesu`・`TSyu-za-` | AIについて・OKです・TSゆーざー | 大文字の略語の後のローマ字は日本語 |
| `yabaiTshatuyasann` | やばいTしゃつやさん | 大文字の子音 1 文字の後ろが、合わせると頭から読めない（`tsh`）ときは、大文字 1 文字＋日本語 |
| `PlanBdeiku`・`McAfeeto` | PlanBでいく・McAfeeと | 英単語＋大文字 1 文字の後の助詞から日本語。`McA` で切らない |
| `kyouhaA`・`kamiwoA4` | きょうはA・かみをA4 | 日本語の後の大文字は英語 |
| `HTTPserver` | HTTPserver | 略語の後が英単語なら英語のまま |

## 案

英字の並び（今と同じ。空白・記号・判定で決まった文節の後で始まる）について、次のように決めます。

1. **英語の始まり**：大文字が、並びの頭か、小文字・数字の直後にある所から英語です（`Kyouha`・`kyouhaA`・`kyouhaMsaizu` の `M`）。英語のすぐ後の大文字（`KeyBoard` の `B`）は、前の英語に続けます。
2. **日本語に戻る所**：大文字で始めた英語の後ろは、次のどれかに当たる所から日本語に戻します。どの場合も、戻した後ろがローマ字として字を残さずに読めること（打ちかけの末尾はよい）を条件にします。
   - a. 大文字が 2 つ以上続いた直後（`AI|nituite`・`OK|desu`・`TS|yu-za-`・`OpenAI|no`）。
   - b. 大文字 1 文字の後ろで、その字が次の字とローマ字にならないとき（`M|saizu`・`T|shatsu`）。
   - c. 後ろが助詞で始まるとき（`Tokyo|nisumu`・`A|nisiyouka`・`Github|dekaku`・`McAfee|to`・`PlanB|deiku`）。助詞は は・が・を・に・で・の・へ・と・も・や・から・まで・より、と「です」「する」です。どこで切るかは、下の「未決」の O1 で決めます。
   - d. 今の english.dat の区切り（`google|tokeiyakusuru`）もそのまま使います。
3. **英語のまま**：上のどれにも当たらなければ、大文字から並びの終わりまで英語です（`Kyouha`・`Takahashi`・`Tokyo`・`I`・`HTTPserver`）。
4. **変えないこと**
   - 小文字だけの並びは今のままです（`kyouhatest`・`googletokeiyakusuru`・`takahashi`）。
   - 大文字を含む英語は、打ったとおりの綴りで流します（今の決まり）。
   - 英語の後の `Space` で半角の空白を付けて流すことも、今のままです。
5. **母音の大文字**：1 で英語になるので、`Agata` は 2c で `A`＋がた になります。`A` 型にできるかは変換次第です。

## 未決だったこと

- **O1：助詞で切る所が 2 つ以上あるとき**
  - 短い方で切ると、`Takahashi` が `Taka|hashi`（は）、`Satoshi` が `Sa|toshi`（と）、`Nakano` が `Naka|no`（の）になります。
  - 長い方で切ると、`Tanakagahashitta` が `Tanakaga|hashitta`（は）になります。
  - fluentim は打っている途中に文節を決めるので、実際にどちらが多く崩れるかは打鍵ごとに試さないと分かりません。
  - 案：下の例の表で両方を作って試し、正しく分かれた数の多い方を選びます。その数を所有者に見せてから決めます。
  - 試した結果（下の「実装したもの」）：短い方・長い方のどちらも、名前の中の「の」「と」で崩れました。そこで、どちらでもなく、変換モデルが語の切れ目と見る助詞の所で切ることにしました。

## 確かめ方（案）

- 例の表：上の Meltype の例と `MsaizunoTshatsu`・`kyouhaMsaizu`・`Kyouha`・`Agata` などを合わせた表を作ります。1 打鍵ずつ判定を返しながら打ち（`crates/mitsume/tests/keys.rs` の `typed_judged` と同じやり方）、Enter で流れた文字列を比べます。
- 小文字だけの並びが変わらないこと：今の英語のテスト（`crates/input/tests/english_*.rs`・`crates/mitsume/tests/keys.rs`）が、そのまま通ること。
- D-Bus ハーネス：大文字の場面を足します。`Kyouha` の確かめは、英字で流れる確かめに変えます。ALL PASSED になること。
- `crates/input` は Windows 版と共通なので、Windows 版も同じに変わります。VM での確かめは、次の版を出すときに行います。

## 直す文書

- `docs/manual.md`：「7. 英単語を混ぜる」の大文字の項。
- `docs/walkthrough.md`：「大文字で始まる日本語のローマ字」の行と、手順の 4。

## 実装したもの（2026-12-28）

- `crates/input/src/english.rs` の `capital_spans`：英字の並びの中で、大文字が印を付ける英語の範囲を返します。
  - 始まり・2a・2b は案のとおりです。英単語の一覧（SCOWL）にある語（`Plan`・`Snake`）は、2b と 2c で切りません。
  - 2c の助詞で切る所は、次の順で決めます。
    1. 英語のすぐ後の大文字 1 文字の後ろが助詞なら、その大文字の直後（`TypeA|nohou`）。
    2. 小文字の綴りから見つかった英単語（english.dat）が大文字から始まっていれば、その終わり（`Github|nipushsuru`）。
    3. 語の読みを固定版のエンジンの公開の `open` で変換し、その 1 番目の候補の語が始まる所（`edge_info`）と重なる、最初の助詞の所。`Kinoshita` は「木下」で 1 語なので切りません。
    4. 変換が使えないとき（English の finder がないとき）は、助詞だけが残る所、なければ助詞の後に 3 かな以上続く最初の所。
  - 後ろの日本語は、小文字の英単語（`push`）を除いて、字を残さずに読めることを条件にします。
- `crates/input/src/lib.rs` の `english_spans`：`capital_spans` の範囲と、今までの区切り（english.dat・組み込みの決まり）を合わせます。重なる今までの区切りは捨てます。ただし、大文字の直前の小文字がかなにならないとき（`keyBOARD` の `key`）は、その小文字も英語に含めます。
- `EnglishFinder::word_starts` を足し、`crates/mitsume/src/keys.rs` の `KeysFinder` が、英単語を探すのと同じ軽い実行環境（文字の LM なし、1 スレッド）で答えます。答えは直近 32 件を覚えます。エンジンは変えていません。
- 例の表（`crates/mitsume/tests/capital.rs`、47 例。1 打鍵ずつ判定を返しながら打ち、Enter で流れた文字列の英字を比べる）の結果：

  | 切る所の決め方 | 正しく分かれた例 |
  |---|---|
  | 短い方 | 38/47 |
  | 長い方 | 40/47 |
  | 変換モデルの語の切れ目（採ったもの） | 44/47 |

  - 採ったものでも分けられなかった 3 例は、テストの表から外し、テストの注に書きました。
    - `Anisiyouka` → Anisiyouka、`Agatanohito` → Agataの人：変換が「兄」「県」と読むので、`A` の後に語の切れ目がありません。
    - `TSyu-za-` → tシューザー：`s` と `yu` が「しゅ」になるので、`TS` の後で打鍵を切れません。
  - `Kyouha` は `Kyou` ＋「は」になります（助詞の前で日本語に戻るため）。案の 3 の例に書いた「`Kyouha` は英語のまま」とは違います。
- 変えたテスト：`crates/input/tests/english_space.rs`（`Kyou`・`KYOU`・`Made` は打ったとおりの英字で流れる。小文字の `kyou`・`made` は今までどおり）、`crates/mitsume/tests/ime.rs`（同音の差の確かめを小文字の `ke` で打つ）、D-Bus ハーネスの (32)（小文字の `made` で打つ）。足したテスト：`crates/input/tests/capital_spans.rs`、`crates/mitsume/tests/capital.rs`、D-Bus ハーネスの (33)。
