# 設定アプリの設計（開発者向け、案）

`config.txt` を手で書かずに fluentim の設定を変えるための、設定アプリの設計の案です。利用者向けの案内ではありません。

## 決めたこと

- **所有者、2026-12-28、原文「1a,2a」**
  - 1a：Linux と Windows で共通の、小さな設定アプリを egui で作る（fcitx5 標準の設定画面と Windows 専用の画面を別々には作らない）。
    - **同日に変更**：原文「そしたらGPUIにすべきだな」。egui をやめて GPUI で作る。Linux と Windows で共通の 1 つのアプリにすることは変えない。
  - 2a：最初の範囲は下の「画面」の項目だけ。学習データの一覧と削除は入れない。

- **所有者、2026-12-29、原文「他のIMEの取り込みは入れない。辞書登録部分を純粋に作成する。」**：単語登録のページを足す。ほかの IME の辞書の取り込みと書き出しは作らない。

## 他の IME の作り（調べたこと、2026-12-28）

ソースを読んだだけで、動かしてはいません。Meltype は GPL-3.0 なので、コードは持ち込みません。

| | Meltype v1.9.0 | 上流（README の「出典とライセンス」）の v2.4.0 |
|---|---|---|
| 技術 | C#・Avalonia | Rust・egui（OpenGL で描画） |
| 設定アプリの大きさ（Linux） | 約 56 MB と描画ライブラリ約 14 MB | 約 24 MB |
| 保存 | 変えるたびに、読み直した設定へ変えた項目だけを重ねる | 変えるたびに、設定の節を丸ごと書く |
| fcitx5 からの入口 | `ExternalOption` でアプリを起動 | 同じ |

どちらも IME とは別のプロセスで、ファイルを通して設定を渡します。fluentim もこの形にします。IME は今も `config.txt` の更新時刻を見て次の打鍵で読み直すので、IME との通信は作りません。

## 設計

### config.txt の書き方

- IME は今までどおり読むだけです。書くのは設定アプリだけです。
- 変えるたびに、そのときのファイルを読み直し、**変えた key の行の値だけ**を書き換えます。注釈・空行・知らない key・並びは残します。
- 同じ key が 2 回あれば、効いている後の行を書き換えます。key がなければ末尾に足します。「既定に戻す」は、その key の行を消します。
- 同じフォルダーの一時ファイルに書いてから置き換えます。IME が書きかけを読むことはありません。
- ファイルが symlink（Home Manager など）か、書けないときは、置き換えずに表示だけにし、理由を出します。
- 窓に焦点が戻ったときに読み直し、エディタで変えた値を画面に出します。

### 画面

| ページ | 項目 |
|---|---|
| 入力 | `hold`（確定の早さ）・`comma`・`edit` |
| 単語登録 | 登録した単語の追加・編集・削除（下の「単語登録」） |
| 表示（Windows だけ） | `pending` |
| 学習とプライバシー | `learn`・`log_exclude`・`log_unknown_apps`。Linux ではほかに `log_xim`・`log`・`log_english` |
| 情報 | 版・設定ファイルのフォルダーを開く・GitHub を開く |

`judgment`・`threshold_nats`・`strong_nats`・`homophones`・`reselected`・`disagreement`・`unknown_word`・`punct`・`stable_k` は、測って決めた値と実験用の key なので画面に出しません。`judgment = marginal` のときは `hold` が効かないので、そのことを画面に出します。

「既定に戻す」は各ページの右上に置き、そのページの key の行を消します。検索欄は付けません（Windows で変換中の文字が次の欄へ漏れる対策が、検索欄にも要るため）。

`log_exclude` の欄は、Enter・欄を離れたとき・窓を閉じるとき・最後の変更から 0.8 秒後に保存します。変換中は保存しません。何もない所をクリックしても欄の焦点は外れないので、時間での保存が要ります。「、」と「，」はカンマとして読みます。

`log_unknown_apps` は学習と入力ログの両方に効きます。画面の説明にもそう書きます。

### 単語登録

- 置き場は `config.txt` の隣の `words.tsv`。1 行に「読み<タブ>単語」で、形容詞だけ 3 列目に「形容詞」と書く。解析と行の書き換えは `crates/config/src/words.rs`。
- 書くのは設定アプリだけで、`config.txt` と同じ `settings/src/file.rs` を通す（読み直してから変えた行だけを書き、一時ファイルから置き換える）。
- IME は打鍵のたびに更新時刻を見て、変わっていれば読み直し、エンジンのユーザー辞書（`UserLexicon`）に入れる。エンジンの読み取りは 1 行の誤りで全体を捨てるので使わず、悪い行だけを飛ばす。
- 種類は「ふつうの語」（エンジンの一般名詞）と「形容詞」だけ。人名・固定句などは、試した文では一般名詞と同じ結果だった。
- 使った回数はエンジンのメモリにだけ持ち、ファイルには書かない（IME が `words.tsv` を書くと、設定アプリとぶつかる）。

### 開き方

- Linux：fcitx5 の設定ツール（`ExternalOption`）と、アプリの一覧（`.desktop`）。
- Windows：スタートメニューと、タスクバーの「あ/A」の右クリック。左クリックは今までどおりオンとオフの切り替え。

### 描画と部品

`gpui` 0.3.0 と、部品集の `gpui-kit` 1.2.0（どちらも Apache-2.0）を使います。GPU のドライバーで描き、Linux は Vulkan か OpenGL、Windows は Direct3D 11 です。窓を開けなかったときは GPUI が返すエラーを受け取り、理由を出して終わります。

### 作り方と配布

- **Rust**：1.100 以上が要ります（`drop_guard` と `trim_prefix_suffix`）。IME と同じ `nix/rust-toolchain.nix` の 1.101.0 で作ります。利用者の nixpkgs の Rust には頼りません（NixOS 26.11 は 1.99.1 で足りません）。
- **ワークスペース**：設定アプリは IME と別の Cargo ワークスペースにし、`Cargo.lock` も分けます。GPUI の crate（約 800 個）を IME の `Cargo.lock` に入れると、IME だけを作るときも全部の取得が要るためです。`crates/config` と `crates/paths` はパスで参照します。
- **Linux の glibc**：GPU のドライバーは OS のものを読み込むので、アプリの glibc が OS より古いと開きません。
  - NixOS：`overlays.default` から入れ、利用者の nixpkgs の stdenv とライブラリで作る形を標準にします。`packages` から直接入れると、flake の nixpkgs が OS より古いときに開きません。
  - deb・rpm：今のパッケージと同じく、配布先の glibc で作ります。
- **Windows のシェーダー**：release ビルドは `fxc.exe`（Windows 専用）を求めますが、`GPUI_SHADERS_DIR` に作成済みの `.cso` を渡せます。`vkd3d-compiler` で Linux の上で作ります。

## 段階

0. **空の窓**：Linux・Windows とも済み。GPUI で進める。
1. **Rust と Nix**：済み。`.#settings`・`.#settings-windows` と、overlay。利用者が入れるのは `fluentim` 1 つで、中身は `.#addon` と `.#settings` をまとめたもの。
2. **設定の読み書きと秘匿検査**
   - 済み：`config.txt` の読み取りを `crates/config`（変換エンジンに依存しない）に分け、行を残して 1 つの key だけを書き換える関数（`edit`）とテストを足した。この crate もファイルに書かないことを秘匿検査で見る。
   - 済み：ファイルへの書き込み。設定アプリの `settings/src/file.rs` だけが書く（`words.tsv` も同じ）。
   - 済み：下の節の秘匿検査。CI では `.#settings` と `.#settings-windows` も作る。
3. **画面**：上の表の項目と、明るい・暗いテーマは済み（`settings/`）。残りはキーボードだけでの操作の確認。
4. **Linux の入口と配布**：済み。fcitx5 の設定ツールからは、間の画面なしで直接アプリが開く（アドオンの設定が `ExternalOption` 1 つだけなので）。アプリの一覧、overlay、deb、rpm。
5. **Windows の入口と配布**：済み。右クリックのメニューの「fluentim の設定…」（`crates/tsf/src/tip/settings.rs`）・スタートメニュー・インストーラー・アイコンと版の情報。`scripts/vm/settings-check.sh` で VM で確かめる。
6. **文書**：済み。

PR は全部まとめて 1 つにします。

## 段階 0 の結果（2026-12-28）

使い捨ての試作（スイッチ・チェックボックス・入力欄）を Rust 1.101 で作って調べました。試作はリポジトリに入れていません。

- **Linux**：Hyprland で、ドライバーと glibc の版が合っていれば Wayland と X11（XWayland）の両方で開き、日本語が出ました。CPU で描く Mesa（lavapipe）でも開きました。5 秒の待機で CPU 時間は増えず、メモリは約 104 MB でした。
- **版が合わないとき**：flake の glibc 2.42 に対して、システムのドライバーが 2.44 を求め、`No GPU adapters found` になりました。glibc だけを 2.44 に替えると開きました。egui の OpenGL・wgpu が開かなかったのも同じずれです。
- **Windows**：exe は Linux で作れました（約 24 MB、リポジトリの Rust 1.101.0）。Windows 11 の VM（RDP の画面）で、起動から約 0.4 秒で窓が開き、`vkd3d-compiler` のシェーダーで文字と部品が正しく出ました。使用メモリは fluentim のエンジンを読み込んだ状態で約 214 MB でした。UI Automation から、スイッチ・チェックボックス・入力欄の名前と、入力欄の値が読めました。
- **Windows の日本語入力**：fluentim で「今日はいい天気です」と打て、変換中の下線も出ました。
- **変換中に別の欄へ移ると、前の変換が続く**：`asita` の途中で次の欄をクリックして `ame` と打つと、「雨」でなく「朝雨」になりました（longbridge/gpui-kit の 4181 番）。入力欄の `Blur` で `ImmNotifyIME(…, CPS_CANCEL, …)` を呼ぶと、前の欄に「明日」が残り、次の欄は「雨」になりました。GPUI は変えずに済みます。この呼び出しは App を借りている間を避け、`cx.spawn` の中で行います。
- **依存**：Linux 500、Windows 366 の crate（egui の案は 219 と 110）。

まだ確かめていないこと：Linux の入力欄での日本語入力、キーボードだけの操作、GNOME・KDE、画面の読み上げソフト、実機の Windows（GPU あり）。

## 設定アプリの試験の結果（2026-12-28）

- **Linux**（Xvfb と lavapipe）：スイッチ・メニュー・入力欄の保存、注釈と知らない key の保持、外での書き換えの反映、`#` を含む値の拒否、ページごとの「既定に戻す」、symlink のときの表示だけの状態、入力の直後に閉じたときの保存と終了を確かめた。
- **Windows**（VM）：スイッチの保存（CRLF を保つ）、変換中は保存しないこと、欄を離れたときの保存、次の入力への変換の漏れがないこと、暗いテーマ、終了を確かめた。
- **Ubuntu 24.04・Fedora 43**：deb と rpm を新しいイメージに入れ、Xvfb と配布先の Mesa（CPU で描く）で窓が開くことを確かめた。`*-check` の中で毎回見る。
- **NixOS**：overlay とシステムの nixpkgs（glibc 2.44）で作ると、システムの Mesa で窓が開いた。
- **NixOS（`packages` から直接）**：2026-12-30 に flake の nixpkgs を glibc 2.44 の版へ上げた後、glibc 2.44 の NixOS（Hyprland）で Wayland と X11（XWayland）の両方の窓が開いた。上げる前の版は同じ画面で開かなかった。
- **Windows の右クリック**：VM の「あ/A」のメニューから開き、終了コード 0 で閉じた（`scripts/vm/settings-check.sh`）。
- **細い字**：gpui 0.3.0 は、Linux で可変フォント（Noto Sans CJK の VF）を一番細い太さで描く。上流では直っている（zed-industries/gpui の 359 番、0.3.0 より後）。次の版を待つ。
- **小さな残り**：入力欄を編集してすぐページを替えると、戻ったときに末尾のカンマが欄に残ることがある。保存される値は正しい。

## 秘匿検査（scripts/check-privacy.sh）との関係

検査 6（`settings`）として足しました。

- **書き込み**：ファイルに書く API は `settings/src/file.rs` の外にない。
- **通信**：`settings/` のソースに通信・HTTP クライアント・コマンドの起動・環境変数の語がない。開く URL は GitHub のページ 1 つだけ。配る 2 つの対象に組み込まれる crate に HTTP クライアントがない（`Cargo.lock` には載るので、対象ごとの木で見る）。
- **外から操作する機能**：`gpui-kit` の `driver`（ソケットで操作を受ける）と `gpui` の `hot-reload`（TCP で受けたコードを当てる）などが無効であることを見る。
- **依存の中の箇所**：147 件を読み、理由を `scripts/privacy-settings-allowlist.tsv` に書いた。`gpui` か `gpui-kit` の版を上げるときは、増えた箇所を読み直す。
- **実際の動き**：Linux で `strace` を付けて動かすと、開いたソケットは X11 と D-Bus への Unix ソケットだけで、待ち受けと外部コマンドの起動はなかった。

`crates/settings/` のパスの禁止はそのまま残します（設定アプリは `settings/` に置いたので当たりません）。

## 残る点

- `gpui` は 0.x で、版を上げると作り直しが要ることがあります。`gpui-kit` は `gpui` の版を固定しているので、2 つを一緒に上げます。
- `fluentim.so` と TSF の DLL は、これらに依存させません。
