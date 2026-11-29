# sekkai M001 の確認手順書

sekkai M001（暗黙確定の最小の骨組み）が作者の機で動くことを確かめる手順です。項目は 2 種類あります。

- **機械で確かめる項目**: コマンドの終了コードで合否が決まります（「機械で確かめる部分」）。
- **人が見て確かめる項目**: 画面を見て判断し、結果を「記録欄」に書きます（「導入」の後半、「Hyprland（text-input-v3）」、「X11」）。

仕様の参照は `sekkai M001 SC3` のように書きます。

## 確認に使う文

すべての節で同じ文を使います。打つときは変換キーも確定キーも押しません。

| 名前 | 文 | 打鍵列（ローマ字） |
|------|----|--------------------|
| 一文 | 今日は、駅前の本屋で新しい辞書を買いました。 | `kyouha,ekimaenohonnyadeatarashiijishowokaimashita.` |
| 短い文（2 文節） | 雨が降る | `amegafuru` |
| 長い文（句点なし） | 私は明日の朝六時に起きて駅まで歩いて授業に間に合うのだろうかと思いながら今夜の予定を考えている | `watashihaashitanoasaharokujiniokiteekimadearuitejugyounimaniaunodaroukatoomoinagarakonnyanoyoteiwokangaeteiru` |

- `,` は「、」、`.` は「。」になります。
- `n` は次の打鍵で決まるまで未変換です（`honnya`・`konnya` のように「ん」の後に母音か `y` が続くときは `nn` と打ちます）。

## 導入

`sekkai M001 SC3`。ここでの目的は 2 つです。作者の機に sekkai を入れ、fcitx5 で `sekkai` を有効にします。sweet-ime と並べて入れても、sweet-ime の設定とデータが変わらないことを確かめます（`sekkai M001 E3`・`N6`）。

### 1. 作る（機械で確かめる）

clean な checkout から始めます。辞書とモデルはリポジトリにありません。

```sh
git ls-files | grep -E '\.(dict|dic|safetensors|swz|gguf)$'   # 何も出なければよい
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"                       # exit 0 ならよい
ls -R "$out"
```

`ls -R` の出力で次を見ます。

- 名前がすべて `sekkai` であること。対象は `lib/fcitx5/sekkai.so`、`share/fcitx5/addon/sekkai.conf`、`share/fcitx5/inputmethod/sekkai.conf`、`share/sekkai/` です。
- `share/sekkai/zenz-v3.1-xsmall/model.safetensors` が Nix ストアの中にあること。
- `bin/` がないこと。

初回のビルドでは、固定出力の取得に通信が要ります。取得するのは Mozc OSS、SudachiDict、zenz のモデル、crate です。取得の後に `sweet-dictc` が `system.dict` を作ります。かかった時間は記録欄に書きます。

### 2. 入れる

**NixOS（推奨）**: sekkai の flake を input にして、fcitx5 の addon に足します。

```nix
# flake.nix
{
  inputs.sekkai.url = "github:YuSabo90002/sekkai";
  # 手元の checkout を使うときは: inputs.sekkai.url = "path:/home/<user>/src/sekkai";

  outputs = { nixpkgs, sekkai, ... }: {
    nixosConfigurations.<host> = nixpkgs.lib.nixosSystem {
      modules = [
        ({ pkgs, ... }: {
          i18n.inputMethod = {
            enable = true;
            type = "fcitx5";
            fcitx5.addons = [
              sekkai.packages.${pkgs.stdenv.hostPlatform.system}.sekkai
              # sweet-ime も並べて入れる場合はここに残す
            ];
          };
        })
      ];
    };
  };
}
```

```sh
sudo nixos-rebuild switch --flake .#<host>
```

**nix profile**: NixOS の設定を変えずに試すときに使います。

```sh
nix profile install github:YuSabo90002/sekkai     # 手元の checkout なら: nix profile install .#default
```

この場合、fcitx5 がプロファイルの addon を読むように、fcitx5 を起動する環境に次を足します。

```sh
export FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}"
export XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
```

### 3. sweet-ime の設定とデータの記録を取る（再起動の前）

```sh
snap() { find ~/.config/sweet-ime ~/.local/share/sweet-ime -exec stat -c '%Y %s %n' {} + 2>/dev/null | sort -k3; }
snap > /tmp/sweet-ime-before.txt
wc -l /tmp/sweet-ime-before.txt
```

### 4. fcitx5 を再起動してログを見る

```sh
fcitx5 -rd 2>&1 | tee /tmp/fcitx5-sekkai.log
```

ログに次の行が出ることを見ます。`<out>` は 1. の `$out` で、NixOS では system の closure の中の同じストアパスです。

```text
sekkai: zenz model loaded from <out>/share/sekkai/zenz-v3.1-xsmall (system.dict: <out>/share/sekkai/system.dict)
```

この行が出れば、モデルはリポジトリでなく、導入済みの addon の出力から読まれています。

### 5. sekkai を有効にする

次のどちらかで、入力メソッドの一覧に `sekkai` を足します。

- `fcitx5-configtool` を使う。
- `~/.config/fcitx5/profile` の `[Groups/0/Items/N]` に `Name=sekkai` を足し、fcitx5 を再起動する。

一覧で次を見ます。

- `Sweet IME` と `sekkai` が別々に並ぶこと（sweet-ime も入れている場合）。
- `sekkai` を選べること。

### 6. sweet-ime の設定とデータが変わらないことを確かめる（使った後）

下の「Hyprland」か「X11」の節で sekkai を使い終えてから実行します。

```sh
snap > /tmp/sweet-ime-after.txt
diff /tmp/sweet-ime-before.txt /tmp/sweet-ime-after.txt && echo "sweet-ime: unchanged"
ls -la ~/.config/sekkai ~/.local/share/sekkai 2>&1   # M001 の sekkai はファイルを書かないので、無くてもよい
```

`sweet-ime: unchanged` と出ればよい結果です。ただし、確認の間に sweet-ime 自身を使った場合は除きます。

## Hyprland（text-input-v3）

`sekkai M001 SC4`。

- **アプリ**: GNOME Text Editor（GTK4、ネイティブ Wayland）を使います。`GTK_IM_MODULE` を設定せずに起動するので、text-input-v3 を通ります。

  ```sh
  env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor   # 入っていなければ: env -u GTK_IM_MODULE nix run nixpkgs#gnome-text-editor
  ```

- **前提**: 「導入」の 4. で `fcitx5 -rd` が動いていて、入力メソッドが `sekkai` であること。

### 手順と見えるはずのもの

1. **preedit が空のとき**: 新しい文書で、まず `Space`・`Enter`・`BackSpace` を押します。空白、改行、1 字の削除がそのまま本文に入ることを見ます（`sekkai M001 E7`）。
2. **一文**: 一文の打鍵列を打ちます。打っている間に次を見ます。
   - preedit は全体に下線つきで出る。決定済みの文節は漢字かな交じり、保留中の文節はひらがなで出る。
   - 印の文字（`▽`・`▼`・`[ ]` など）は preedit に入らない。
   - 打ちかけのローマ字（例 `k`）は、preedit の末尾に英字のまま出る。
   - 打鍵の直後は、打った分がひらがなで出る。判定が戻ると preedit が漢字かな交じりに変わる。入力は止まらない。
3. **左からの流れ**: 打ち進めると、先頭の文節から順に preedit の外（本文）へ流れます。流れた直後に、preedit に文節が 3 つ以上残っていることを見ます。
4. **句点**: `.` を打つと、preedit の残りがすべて漢字かな交じりになることを見ます（保留の決定）。続けて次の文字（例 `a`）を打つと、「。」までが本文に流れ、`a` から新しい preedit が始まることを見ます。
5. **短い文**: 短い文 `amegafuru` を打ち、少し待ちます。preedit が「雨が降る」（またはその一部がひらがな）のまま残り、自動では流れないことを見ます（`sekkai M001 E4`。右に 3 文節がそろわないため）。
6. **Enter**: 文の途中で `Enter` を押すと、preedit の全部が本文に流れたうえで改行が入ることを見ます。
7. **長い文**: 長い文を句点なしで打ちます。preedit が長くなっても打った文字が失われず、`Enter` で全部流れることを見ます。
   - 途中で自動で流れた回数は、モデルの出力に依ります。合否の対象にせず、所見として記録欄に書きます。
   - preedit が 4000 バイトを超えると fcitx5 が preedit を送らず、preedit が見えなくなることがあります（M001 の長い文は約 150 バイトなので通常は起きません）。見えなくなっても、`Enter` で流せば打った文字は失われないことを確かめます。
8. 結果を「記録欄」に書きます。

## X11

`sekkai M001 SC5`。Hyprland の XWayland の上で、X11 のアプリを使って確かめます。

- **アプリ**: xterm を使います（fcitx5 の XIM の経路）。

  ```sh
  XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 xterm -fa 'Noto Sans Mono CJK JP' -fs 12 &
  # 入っていなければ: XMODIFIERS=@im=fcitx nix run nixpkgs#xterm -- -fa 'Noto Sans Mono CJK JP'
  ```

- **GTK のアプリで確かめる場合**: ネイティブ Wayland で動かないように X11 に固定し、fcitx5 の IM モジュールの経路を使います。

  ```sh
  GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad &
  ```

- **前提**: fcitx5 の `xim` addon が有効なこと。「機械で確かめる部分」の確認は `xim` を外して動かしますが、作者の機の fcitx5 では外しません。

### 手順と見えるはずのもの

1. **preedit が空のとき**: `Space`・`Enter`・`BackSpace` がそのままアプリに入ることを見ます（`sekkai M001 E7`）。
2. **一文**: Hyprland と同じ一文を打ちます。次を見ます。
   - 決定済みは漢字かな交じり、保留中はひらがなで preedit に出る。xterm では fcitx5 の窓に出ることがある。
   - 先頭から左に流れる。
   - 句点の後の次の打鍵で、句点までが流れる。
3. **フォーカス移動（末尾が `n`）**: 末尾を打ちかけの `n` にした状態（例 `kyouhan`）で、別の窓にフォーカスを移します（マウスか Hyprland のキー）。元の窓に戻り、preedit の全部が本文に入っていて、末尾の `n` が「ん」になっていることを見ます（`sekkai M001 E8`）。
4. **フォーカス移動（末尾が `k`）**: 同じように末尾を打ちかけの `k` にして（例 `kyouhak`）フォーカスを移します。`k` が英字のまま本文に入り、打った文字が失われていないことを見ます（`sekkai M001 E8`・`N8`）。
5. 結果を「記録欄」に書きます。

## config.txt

`sekkai M005 SC4`。sekkai の設定は `$XDG_CONFIG_HOME/sekkai/config.txt`（既定は `~/.config/sekkai/config.txt`）の 1 ファイルだけです。設定画面はありません。ファイルは作者がエディタで書きます。sekkai はこのファイルを読むだけで、書きません（`sekkai M005 N4`）。

### 書き方

- 1 行に `key = value` を 1 つ書きます。最初の `=` で key と value に分け、前後の空白は除きます。
- `#` から行末までは注釈です。空行は飛ばします。
- 同じ key を 2 回書いたときは、後の行が勝ちます。
- 書かなかった key は既定値になります。

```text
# ~/.config/sekkai/config.txt の例
hold = 1          # 右に 1 文節そろえば流す
stable_k = 3      # 区切りが 3 回の判定を生き延びた文節だけを数える
punct = attach
zenz_model = xsmall
```

### key・値の範囲・既定値

| key | 値の範囲 | 既定値 | 意味 |
|-----|----------|--------|------|
| `threshold_nats` | 有限で 0 以上の数 | `3.0` | 文節の確信度の閾値（nats） |
| `strong_nats` | 有限で 0 以上の数 | `1.39` | 同音異義語の差がこれ以下なら強い同音異義語として保留する（nats） |
| `hold` | 1〜4 の整数 | `3`（測定で決めた値） | 文節を流すのに右に要る入力の文節の数 |
| `homophones` | `true`・`false` | `true` | 保留条件: 同音異義語 |
| `reselected` | `true`・`false` | `true` | 保留条件: 選び直された文節 |
| `disagreement` | `true`・`false` | `true` | 保留条件: 制約あり・なしの不一致 |
| `unknown_word` | `true`・`false` | `true` | 保留条件: 辞書にない語 |
| `punct` | `attach`・`count` | `attach` | 句読点（「、」「。」「，」「．」「？」「！」）の扱い。`attach` は前の文節に付けて一緒に流し、文節として数えない。`count` は今までどおり 1 つの文節として数える |
| `stable_k` | 1 以上の整数 | `1`（測定で決めた値） | 区切りの安定 K。流す文節の右の文節のうち、区切りが K 回の判定（主ループに反映された判定）を生き延びたものだけを数える。`1` は数え方 `eng`（いちばん右の入力中を除いた右のエンジン文節の数） |
| `zenz_model` | `xsmall`・`small` | `xsmall` | 判定に使う zenz v3.1 のモデル |

`stable_k` と `hold` の既定値は、tacitype の `docs/public-corpus.md` の節「数え方の比較（M005）」の記録「sekkai の既定: `stable_k = 1`・`hold = 3`（E5 の (1)）」から写しました。Tatoeba 全文の主設定で `eng` の誤確定率の Wilson 95 % 区間が `gold` と重なったので、`eng`（`stable_k = 1`）を既定にしています。ほかの既定値は M004 までと同じです。`right_context` は key ではありません（書くと知らない key になります）。

### 再読込のきっかけとログ

- sekkai は、打鍵のたびに config.txt の更新時刻（mtime）を前に読んだときと比べ、違えば読み直します。保存しただけでは読みません。**保存の後の次の打鍵**で読み直し、その打鍵から新しい値が効きます。fcitx5 の再起動は要りません。最初の打鍵でも 1 回読みます。
- ファイルを消すと、次の打鍵で既定値に戻ります。
- 入力の文脈（アプリの入力欄）ごとに読み直します。別のアプリに移ったときは、そのアプリでの次の打鍵で読み直します。
- 読み直すたびに、fcitx5 のログ（`fcitx5 -rd` の端末）に、効いている値の 1 行が出ます。打った文字はログに出ません。

```text
sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, stable_k = 1, zenz_model = xsmall
```

### 書き間違えたとき（`sekkai M005 E6`・`E7`）

どの場合も IME は落ちず、打った文字は失われません。

- config.txt がない、または空（注釈だけを含む）のときは、上の表の既定値で動きます（`sekkai M005 E7`）。
- 知らない key は無視し、ログに 1 行出します。例 `sekkai: config.txt:2: 知らない key "foo" を無視しました`
- 値が不正な key は、その key だけ既定値に戻し、ログに 1 行出します。ほかの key は書いた値のままです。例 `sekkai: config.txt:3: key "hold" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`
- `=` のない行は飛ばし、ログに 1 行出します。
- 読めないファイル（権限がないなど）は既定値で動き、ログに 1 行出します。

### 打っている途中で書き換えたとき（`sekkai M005 E8`）

preedit が空でないときに config.txt を書き換えて保存しても、いまの preedit は流れも消えもしません。次の打鍵で読み直し、その次に反映される判定から新しい値が効きます。読み直しの前に走っていた判定の結果は捨てられ、今の読みで判定し直します。

### zenz の small の選び方

`zenz_model = small` を書いて保存すると、次の打鍵で small の読み込みが始まります。

- small は導入済みの出力の `share/sekkai/zenz-v3.1-small/` から読みます（`SEKKAI_ZENZ` を設定しているときはそのパス）。
- 読み込みは主ループの外で行います。読み込みの間も打鍵は止まらず、前のモデル（xsmall）で判定が続きます。
- 読み込みが終わると、ログに `sekkai: zenz model small loaded from <out>/share/sekkai/zenz-v3.1-small` の 1 行が出て、それ以後に反映される判定はすべて small のものになります。
- small が見つからない・読めないときは、ログに `sekkai: zenz model small not found; keeping the current model` の 1 行が出て、前のモデルのまま動きます。
- `zenz_model = xsmall` に戻すか行を消すと、同じように xsmall に戻ります。

### 作者が導入済みの sekkai で確かめる手順

機械の確認（下の「機械で確かめる部分」）では、導入済みの sekkai での流れ方の違いは見えません。次を自分の機で見て、結果を「記録欄」の「config.txt」の書式で残します。上の「導入」で入れた sekkai を使い、`fcitx5 -rd` を端末で起動しておきます。

1. この節の key の一覧・値の範囲・既定値が書かれていることを見る。
2. config.txt を消した状態（`mv ~/.config/sekkai/config.txt ~/.config/sekkai/config.txt.bak` など）で fcitx5 を起動し、1 文字打って、ログに効いている値の 1 行（`stable_k = 1`・`hold = 3` を含む）が出ることを見る。
3. text-input-v3 のアプリで「一文」を打ち、流れ方を記録欄に残す。次に config.txt に `hold = 1` を書いて保存し、同じ一文を打って、前より早く左から流れることを見る。
4. `stable_k = 3` を書いて保存し、同じ一文で流れが遅くなる（区切りが 3 回の判定を生き延びるまで流れない）ことを見る。`punct = count` と `punct = attach` を切り替え、「今日は、」のあとで「、」が preedit に単独で残るか、前の文節と一緒に流れるかが変わることを見る。
5. 文を打っている途中（preedit が空でない）で config.txt を書き換えて保存し、いまの preedit が流れも消えもしないこと、次の打鍵から新しい値で流れることを見る。
6. `zenz_model = small` を書いて保存し、打ち続けている間も入力が止まらず、ログに small を読み込んだ 1 行（パスが導入済みの出力の `share/sekkai/zenz-v3.1-small`）が出ることを見る。`foo = 1`（知らない key）と `hold = 9`（不正な値）を書き、ログにそれぞれ 1 行出て、IME が動き続けることを見る。
7. 見た結果（日付・アプリ名・書いた値・流れ方の違い・気づいた点）を記録欄の「config.txt」の書式で残す。

終わったら config.txt を元に戻します（`mv ~/.config/sekkai/config.txt.bak ~/.config/sekkai/config.txt` など）。

## 候補窓

`sekkai M006 SC6`。候補表示中（Ctrl+J か変換キーを押した後）の候補は、fcitx5 の候補窓（classicui が描く `CommonCandidateList`）に出ます。sekkai は独自の窓を作りません（`sekkai M006 N3`・`E13`）。

- **アプリ**: GNOME Text Editor（GTK4、text-input-v3）を使います。起動の仕方は「Hyprland（text-input-v3）」と同じです。
- **前提**: 「導入」で入れた sekkai を有効にして、`fcitx5 -rd` を端末で起動しておきます。fcitx5 の `classicui` は有効のままにします。

### 手順と見えるはずのもの

1. **自動の部分**: 下の「機械で確かめる部分」の `run-dbus-harness.sh` を走らせ、候補窓の場面がすべて `ok` で終わることを見ます。これは補助の証拠で、下の 2.〜6. の代わりにはなりません。
2. GNOME Text Editor で一文の打鍵列を打ち、`Ctrl+J` を押します。
3. fcitx5 の候補窓が出ることを見ます。見えるはずのものは次のとおりです。
   - 候補窓の下の欄（`setAuxDown`）に、選んでいる候補の範囲の読み（ひらがな、印なし）が出る。
   - 候補が縦に並ぶ。同じ範囲の別表記と、範囲の違う候補（区切りの違う候補）が並ぶ。`Ctrl+J`（と変換キー）で次の候補、上矢印で前の候補に移ると、範囲の違う候補を選んだときに下の欄の読みが変わる。
   - 選んでいる候補に fcitx5 の印（反転など）がつく。候補に番号のラベルは出ない（数字は文字として打たれます。`sekkai M006 E6`）。
   - preedit では、先頭の文節（選んでいる候補の表記）だけが強調され、ほかの区間は下線だけ。
4. 左右の矢印で範囲を縮める・伸ばし、下の欄の読みと候補が作り直されることを見ます。候補をマウスでクリックすると、その候補が選ばれるだけで、本文には流れないことを見ます。
5. fcitx5 の候補窓のほかに sekkai の窓がどこにも出ていないことを見ます。`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない` の 2 行が `ok` であることを見ます（`sekkai M006 E13`）。
6. 見た結果を「記録欄」の「候補窓」の書式で残します。

- 判定が戻る前に `Ctrl+J` を押したときは、範囲のひらがなだけの候補で出て、判定が戻ると候補が作り直されます。
- 候補が 1 つだけのときは、その 1 つと範囲だけが出て、巡回しても変わりません（`sekkai M006 E2`）。
- fcitx5 の classicui が候補窓を描かない環境では、その旨を記録欄に書きます（独自の窓には切り替えません）。

## 機械で確かめる部分

devShell の中で動かします。D-Bus の確認は、私的な D-Bus と私的な fcitx5 だけを使います。作者のデスクトップの fcitx5 と設定には触れません。Wayland と X11 の表示も要りません。

```sh
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"
CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml
CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"
```

`run-dbus-harness.sh` は、作った addon を私的な fcitx5 に読み込ませ、`ProcessKeyEvent` で打鍵を送ります。届いた `CommitString` と `UpdateFormattedPreedit` を見て、次を確かめます。

- fcitx5 のログに `sekkai: zenz model loaded from $out/share/sekkai/zenz-v3.1-xsmall` がある（`sekkai M001 SC3`）。
- preedit が空のときの Space・Return・BackSpace を食べない（`sekkai M001 E7`）。
- 短い文では何も流れない。preedit に印の文字がなく、全区間に下線がつく（`sekkai M001 E4`）。
- `.` の後の打鍵で、「。」で終わる確定文字列が届き、新しい preedit が残る。
- preedit があるときの Return は、確定文字列が届いたうえで食べられない。
- `n` だけを打って `FocusOut` すると「ん」、`k` だけを打って `FocusOut` すると `k` が届く（`sekkai M001 E8`）。
- config.txt の場面（`sekkai M005 SC4`）。私的な fcitx5 の `XDG_CONFIG_HOME` は一時ディレクトリで、作者の `~/.config` には触れません。書き換えのたびに mtime を明示的に進めます。
  - config.txt がないとき、ログに既定値の 1 行が出る（`sekkai M005 E7`）。
  - `hold = 1` を書くと、同じ打鍵列で既定値より早く流れる。さらに `stable_k = 50` を書くと、`stable_k = 1` より流れが遅れる。
  - 知らない key と `hold = 9` で、ログに 1 行ずつ出て、IME が動き続ける（`sekkai M005 E6`）。
  - preedit が空でないときに書き換えても、次の打鍵で preedit が流れず消えない（`sekkai M005 E8`）。
  - `zenz_model = small` で、ログに `$out/share/sekkai/zenz-v3.1-small` から small を読んだ 1 行が出て、読み込みの間の打鍵が失われない。
- 候補窓の場面（`sekkai M006 SC6`）。候補窓は入力の文脈の `UpdateClientSideUI` の信号（候補・選んでいる位置・auxDown）で受けます。私的な fcitx5 は `classicui` を外して動かし、文脈は `CLIENT_SIDE_INPUT_PANEL` の能力を立てています。
  - preedit が空のとき、Ctrl+J・変換・Ctrl+K・Esc・左右上下の矢印・Home・End・Tab を食べず、何も確定しない（`sekkai M006 E1`）。
  - 一文を打って Ctrl+J を押すと食べられ、`UpdateClientSideUI` が届き、候補が 1 つ以上・最初の候補を選んでいる・auxDown が空でない・HighLight の区間がちょうど 1 つで先頭・カーソルが 0。
  - もう一度 Ctrl+J を押すと、選んでいる位置が進む。
  - Esc で preedit が Ctrl+J の前と同じに戻り、候補が消える（`sekkai M006 E4`）。
  - 候補表示中の Ctrl+K で確定文字列が届く。候補表示中の Enter で全部が確定して Return が食べられない。preedit があるときの左矢印で全部が確定して食べられない。
  - 決めた文で候補を最後まで巡回すると、auxDown（範囲）が 2 通り以上になる（区切りの違う候補）。
  - 全場面の preedit の更新で、見える書式（`DontCommit` を除く）が `Underline` か `Underline | HighLight` だけ、HighLight は候補が出ている間の 1 区間だけ、印の文字がない（最後に 1 回の検査）。

長い文で自動で流れた回数と、打鍵から preedit の更新が止まるまでの時間、候補の数と巡回で見えた範囲の数は、合否にせず `finding:` の行に出ます。

人が見て確かめる項目は、上の「導入」の 2.〜6.、「Hyprland」、「X11」、「config.txt」の「作者が導入済みの sekkai で確かめる手順」、「候補窓」の 2.〜6. です。機械の確認では代わりになりません。

## よくある失敗

| 見え方 | 原因と対処 |
|--------|------------|
| 入力メソッドの一覧に `sekkai` がない | fcitx5 が addon を見つけていません。NixOS では `i18n.inputMethod.fcitx5.addons` に入れてから `nixos-rebuild switch` し、ログインし直します。`nix profile` では `FCITX_ADDON_DIRS`・`XDG_DATA_DIRS` を fcitx5 の起動環境に足します。 |
| 打った英字がそのまま入る（ログに `sekkai: system.dict not found` か `sekkai: zenz model not found`） | 資産が見つかっていません。`$out/share/sekkai/` を確かめます。試しに別の場所の資産を使うときは、`SEKKAI_DICT`（ファイル）と `SEKKAI_ZENZ`（ディレクトリか `.swz`）で指定できます。 |
| X11 のアプリで英字が直接入る | XIM の経路が使えていません。`XMODIFIERS=@im=fcitx` を付けて起動したか、fcitx5 の `xim` addon が有効かを確かめます。GTK のアプリでは `GDK_BACKEND=x11` を忘れると、ネイティブ Wayland で動いてしまいます。 |
| Hyprland で preedit が見えない | アプリが text-input-v3 を使っていません。`GTK_IM_MODULE` を外して起動します。GTK4 のアプリを使います。 |
| preedit に下線が出ない | Hyprland の input-method-v2 では下線が届かないことがあります（既知の制約）。状態は文字種（漢字かな交じり・ひらがな）で見ます。 |
| 判定が遅く、ひらがなのまま続く | 判定は作業スレッドで動くので、打鍵は止まりません。`fcitx5 -rd` のログで、ほかの重い処理と重なっていないかを見ます。時間は記録欄に所見として書きます。 |
| `run-dbus-harness.sh` が `fcitx5 did not start` で止まる | devShell の外で動かしています。`nix develop -c` を付けます。 |

## 記録欄

確認のたびに、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD

| 項目 | 内容 |
|------|------|
| sekkai の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ | 例 GNOME Text Editor 47.x（Wayland）、xterm 39x（X11） |
| 導入 | NixOS の設定 / nix profile、初回の nix build の時間 |
| ログの行 | `sekkai: zenz model loaded from ...` の写し |
| sweet-ime の設定とデータ | unchanged / 変わった（diff の写し） |
| Hyprland: 空の Space・Enter・BackSpace | ok / ng |
| Hyprland: 一文（流れた文の写し） | |
| Hyprland: 短い文が流れない | ok / ng |
| Hyprland: 句点・Enter | ok / ng |
| Hyprland: 長い文（自動で流れた回数、失われた文字の有無） | |
| X11: 一文（流れた文の写し） | |
| X11: フォーカス移動（末尾 `n` → ん、末尾 `k` → k） | ok / ng |
| 気づいた点 | |
```

config.txt の確認（「config.txt」の「作者が導入済みの sekkai で確かめる手順」）は、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD config.txt

| 項目 | 内容 |
|------|------|
| sekkai の commit | `git rev-parse HEAD` の値 |
| アプリ | 例 GNOME Text Editor 47.x（Wayland） |
| config.txt がないときのログの行 | `sekkai: config: ...` の写し |
| 既定値での一文（流れた文の写し、流れた回数） | |
| `hold = 1`（書いた値と流れ方の違い） | |
| `stable_k = 3`（書いた値と流れ方の違い） | |
| `punct = count` / `punct = attach`（「今日は、」の「、」の残り方） | |
| 打っている途中の書き換え（preedit が流れず消えないか） | ok / ng |
| `zenz_model = small`（ログの行の写し、入力が止まらないか） | |
| `foo = 1`・`hold = 9`（ログの行の写し、IME が動き続けるか） | |
| 気づいた点 | |
```

候補窓の確認（「候補窓」の 2.〜6.）は、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD 候補窓

| 項目 | 内容 |
|------|------|
| sekkai の commit | `git rev-parse HEAD` の値 |
| アプリ | 例 GNOME Text Editor 47.x（Wayland） |
| 範囲の欄（`setAuxDown` に範囲の読みが出たか、左右で作り直されたか） | ok / ng |
| 区切りの違う候補の例の有無（巡回で範囲の欄が変わる候補があったか） | あり / なし |
| 番号のラベルが出ないこと・クリックで選ぶだけで流れないこと | ok / ng |
| sekkai 独自の窓が出ないこと・check-privacy の窓の 2 行 | ok / ng |
| 気づいた点 | |
```
