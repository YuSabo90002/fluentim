# Windows 版の計画（開発者向け）

fluentim を Windows（TSF）でも動かすための計画と、ここまでに分かったことをまとめた文書です。利用者向けの案内ではありません。計画した段階（M001〜M005）は、2026-12-19 にすべて main に入りました。M003 で、Nix で作ったインストーラーから入れて、メモ帳と Edge でローマ字を打つと暗黙確定するところまで、M004 で候補の窓・編集モード・config.txt、M005 で学習と秘匿欄の門までできました。試すときの手順は [windows-install.md](windows-install.md) と [windows-usage.md](windows-usage.md) にあります。

この計画は 2026-12-18 に GSD Path のプログラムとして始め、最初の段階（M001）を 2026-12-19 に main へ入れました。そのあとは GSD Path のパイプラインを使わず、普通のブランチと PR で進めます。M001 の計画・調査・レビューの全文は、タグ `milestone/001-windows-build-skeleton`（マージ 8bcab19）の `.project/` に残っています。

## 目指す形

- Linux（fcitx5）と Windows（TSF）の両方で、同じ暗黙確定の日本語 IME として動く。判定・入力の状態機械・変換（固定版の Mitsume）・ローカル学習は Rust の共通 crate にし、同じ打ち方で同じ候補が出る。fcitx5 版は今のまま動き続ける。
- （2026-12-28 から、インストーラーは MSI ではなく Inno Setup で、GitHub Actions が作る。[release.md](release.md)。下の MSI・wixl・`msi-check.sh` の記述は、0.2.1 までの記録。）
- Windows 版は Linux の Nix からクロスビルドし、インストーラー（MSI）で他の人にも配れる形にする。

## 決めたこと（所有者の判断）

- 入力の仕組みは **TSF だけ**。IMM32 は作らない。
- ビルドは **Linux の Nix からクロスビルド**。ツールチェーンは **clang-cl（MSVC 形式）**。Microsoft の Visual Studio ライセンスに同意済み（`microsoftVisualStudioLicenseAccepted`）。mingw は使わない。クロスビルドが通らないと記録で示せたときに限り、VM 上の MSVC でのビルドに切り替えてよい。
- 対象は **Windows 10/11 の x86_64、AVX2・FMA・F16C 必須**（Linux 版と同じ CPU の床）。Windows 11 は WinBoat の VM で確かめ、Windows 10 は未確認と書く。ARM64 は対象外。
- **署名はしない**（この計画の間）。未署名なので導入時に SmartScreen の警告が出る。そのことを導入の文書に書き、署名は後で足せる形にしておく。
- Windows の機能に入れるもの: ローカル学習（既定で有効）、Ctrl+J の選び直しと矢印キーの編集モード、config.txt（Linux と同じキー）、秘匿欄では覚えない仕組み。Windows の入力ログは入れない。
- 検証は、Linux から WinBoat の Windows 11 VM に SSH して自動で行う（[windows-vm.md](windows-vm.md)）。

## してはいけないこと

- IME からネットワークにつながない。更新の確認もしない。
- GPU と、固定版 mitsume-engine（ggml）以外の推論ライブラリ（onnxruntime・DirectML・llama.cpp など）を使わない。
- IMM32 と ARM64 は作らない。
- fcitx5 版を壊さない。どの段階でも、workspace のテストと D-Bus ハーネス（`ALL PASSED`）が通っていること。
- 固定版 mitsume-engine の推論のコードを変えない。別の版（rev）にも移らない。ビルドの手順（build.rs・CMake の設定）を Nix で直すのだけはよい。
- パスワード欄・入力が無効な欄など、秘匿の欄で学習も記録もしない。

## 守ること

- 共通 crate（rule・input・mitsume・学習）は特定の OS に依存させない。
- `scripts/check-privacy.sh` と出所の検査は Linux で通り続け、Windows にも当てはまる形のものを足す（ネットワーク API なし、書き込みは記録・学習の書き手だけ）。
- 第三者のライセンスと帰属表示（Mitsume のエンジンとモデル、ggml、SCOWL、Mozc の単漢字表、Unicode のデータ）は、Nix の出力と同じくインストーラーにも入れる。
- Windows では速さ（遅延）を合否の条件にしない。VM では静かな機械で測れないため。Linux の遅延の決まりはそのまま。

## 全体の合格条件

1. WinBoat の Windows 11 VM で、インストーラーから入れた fluentim が日本語の入力方式として現れ、メモ帳とブラウザーの入力欄でローマ字を打つと、変換キーなしで暗黙確定する。
2. Windows で、Ctrl+J の選び直し、矢印キーの編集モード、ローカル学習（選び直した候補が次から先に出て、再起動しても残る）、config.txt のキーが Linux と同じように動く。
3. Windows で、パスワード欄と入力が無効な欄では何も覚えない（そこで打っても学習のファイルが変わらない）。
4. 最後の段階でも、Linux の fcitx5 版が workspace のテストと D-Bus ハーネス（`ALL PASSED`）を通る。
5. Windows のインストーラーが Linux の Nix のコマンド 1 つでできる。Windows のビルドにはネットワークのコードも、固定版 mitsume-engine（ggml）以外の推論ライブラリも入っていない。
6. 決まった読みの一覧で、Windows 版と Linux 版が同じ変換候補を返す。

### 最終のビルドでの確認（M005、2026-12-19）

| 条件 | 確かめたこと | 結果 |
|------|--------------|------|
| 1 | `scripts/vm/msi-check.sh`: MSI を入れて（exit 0）メモ帳と Edge で `kyouhaiitenkidesu` を打つと「今日はいい天気です」、外して（exit 0）フォルダーが消える | ok |
| 2 | `scripts/vm/edit-check.sh`（候補の窓・クリック・編集モード・オンとオフ・config.txt、メモ帳と Edge）、`scripts/vm/learn-check.sh`（選び直した候補が `history.tsv` に入り、新しく開いたメモ帳と Edge で先に出る） | ok |
| 3 | `scripts/vm/learn-check.sh`: Edge のパスワード欄（キーボード無効・空の文脈）で打っても学習のファイルに入らない。同じキーを textarea で打つと入る | ok |
| 4 | `cargo test --workspace`、D-Bus ハーネス `ALL PASSED`（250） | ok |
| 5 | `nix build .#msi-windows`、`scripts/check-windows-tsf.sh`（通信の DLL を読み込まない）、`scripts/check-privacy.sh`、`scripts/check-inference-libs.sh` | ok |
| 6 | `scripts/vm/parity-check.sh`: 10 個の読みで Windows 版と Linux 版がバイト単位で同じ | ok |

ほかに `scripts/vm/tsf-check.sh`・`scripts/vm/core-tests.sh`（Windows の core・log・paths のテスト 22 個）も通った。「再起動しても残る」はアプリを開き直して確かめた（Windows の再起動では確かめていない）。所有者の手での walkthrough はまだ。

## 段階

### 済み: M001 — Windows ビルドの骨組み（2026-12-19、main の 8bcab19）

- `nix build .#parity-probe-windows` 1 つで、固定版 mitsume-engine から Windows x86_64 の一致確認プローブ（`fluentim-parity-probe.exe`）ができる。静的 CRT で、読み込む DLL は Windows のシステム DLL だけ（`scripts/check-windows-output.sh` で確かめる）。
- CPU の床の検査（`nix/windows-floor-guard.sh`）: `-march=native` などがコンパイルに混ざるとビルドが失敗する。
- VM への鍵だけの SSH の手順と preflight: [windows-vm.md](windows-vm.md)、`scripts/vm/preflight.sh`。
- 一致確認: `scripts/vm/parity-check.sh` が VM で Windows 版のプローブを動かし、10 個の読みで Linux 版とバイト単位まで同じ候補が出ることを確かめた。
- 打鍵の経路の試作: `scripts/vm/typing-spike.sh` が SSH からその場限りの対話型スケジュールタスクを起こし、VM のメモ帳に本物のキーで `fluentim 123` を打ち、UI Automation で読み戻せた。
- Linux 版のドキュメントの修正（入力ログと学習、導入、M008 の記録への注記、walkthrough の学習の手順）。

### 済み: M002 — 共通の core（PR #8、main の 972111a）

fcitx5 に依存しない部分を、OS を選ばない crate（仮の名前 `fluentim-core`）に移す。Linux の動きは変えない。

1 つの PR にまとめた（ブランチ `windows-m002-core`）。

- `crates/core`（fluentim-core）に、判定の worker・config.txt・学習の tracker・記録と学習の門・文脈ごとの流れ（`Session`）を移した。門は中立の `FieldInfo`（アプリ名・秘匿の欄か・XIM か）を `Field` の trait を通して受け、アプリ名は `/` と `\` で区切り、末尾の `.exe` を外して比べる。
- fluentim-paths: Windows では既知フォルダー（設定は RoamingAppData、データは LocalAppData）と、モジュール（DLL・EXE）の場所（`module_dir`）。環境変数は読まない。
- fluentim-log: Windows では入力ログを書かない（`log_dir` は `None`）。学習は `%LOCALAPPDATA%\fluentim\learn` に置き、フォルダーは保護した DACL（自分と SYSTEM だけ）で作り、広いグループ（Everyone・Users・Authenticated Users・Guests など）に許すフォルダーとファイルには書かない。
- 束の探し方: Unix では `XDG_DATA_DIRS` を `split_paths` で区切り、Windows ではモジュールの隣の `mitsume-v1-nano` を見る。
- `nix build .#core-windows` で中立の crate（rule・input・mitsume・core・log・paths）を M001 のツールチェーンで Windows 向けにビルドし、`scripts/vm/core-tests.sh` でそのテストを VM で走らせる（11 の実行ファイル、21 件が通った）。
- `scripts/check-privacy.sh` は `crates/core/src` も調べ、依存の木と依存のソースを Windows の対象（x86_64-pc-windows-msvc）でも調べる。

- 移すもの: 判定の worker、config.txt の読み取りと `Settings`、学習の tracker、記録・学習の門（fcitx の `CAP_*` ではなく中立の欄の情報を受ける）、`\` と `.exe` を扱えるアプリ名の取り出し、文脈ごとの流れ。
- fluentim-fcitx5 は keysym の変換、C ABI、`CAP_*` から中立の情報への対応だけにし、移したモジュールを再公開して、fcitx5 のテストと fluentim-eval を書き換えずに通す。
- fluentim-paths・fluentim-log に Windows の分岐を足す: 既知フォルダー（学習は LocalAppData、設定は RoamingAppData）、DLL の場所からの束の探し方、`split_paths`、保護した DACL でのフォルダー作成と、広いグループに許すフォルダーへの書き込み拒否。入力ログの書き手は unix だけにする。
- `scripts/check-privacy.sh` のパスと環境変数の一覧も、移すのと同時に広げる。
- 中立の crate（rule・input・mitsume・core・log・paths）が M001 のツールチェーンで Windows 向けにビルドできる。

合格の目安: D-Bus ハーネスが `ALL PASSED`、Linux の walkthrough（暗黙確定・Ctrl+J・編集モード・config.txt・学習）が前と同じ、workspace のテストと秘匿検査が通る、中立の crate が Windows 向けにビルドできる。

### 済み: M003 — TSF での打鍵とインストーラー（PR #9、main の e478883）

1 つの PR にまとめた（ブランチ `windows-m003-tsf`）。できたもの:

- `crates/tsf`（fluentim-tsf）: windows-rs の `cdylib` のテキスト入力プロセッサー。
  - `keys`: VK から `Input` への表（fcitx5 の keysym の表と同じキー）。
  - `text`: commit と preedit を UTF-16 の範囲に直す。
  - `tip`: COM のオブジェクト。
    - `OnTestKeyDown` は preedit が空なら文字だけを取り、preedit があれば表のキーをすべて取る。
    - `OnKeyDown` は機械を動かして同じ編集セッション（同期）で書き、機械が使わなかったキー（Enter・移動のキー）は食べなかったと返してアプリに届ける。
    - 判定の結果は worker から同じスレッドのメッセージ専用の窓に知らせ、非同期の編集セッションで書く。
    - 書き方: composition の範囲を commit + preedit にし、`ShiftStart` で commit を外に出す（だめなら終了して preedit の上に始め直す）。preedit が空なら composition を終える。
    - 表示属性: 下線、選んでいる文節は強調。
  - `setup`: COM・プロファイル・カテゴリーの登録と、利用者ごとの有効化（`InstallLayoutOrTip`）。DLL の `DllRegisterServer` と `fluentim-setup.exe` が使う。
- プロセス内で安全に動かすための仕組み:
  - エンジンは、そのスレッドの文書に焦点が来たとき（有効化のときか、そのあと）に worker のスレッドで開く。TSF は入力方式を切り替えると explorer などにも DLL を読み込むので、焦点の来ないプロセスでは開かない。
  - 開く前に、束の 4 つのファイルの大きさを、ビルドのときに記録した値と比べる。
  - エンジンを開いたら `DllCanUnloadNow` は `S_FALSE` を返し続ける。
  - すべての COM の入口で panic を止め、MXCSR を戻す。
  - 学習は `fluentim_core::forbid_learning` で切っている（M005 で AppContainer のプロセスだけにした）。
- `nix build .#tsf-windows`: DLL（`fluentim-tsf-<版>.dll`）、`fluentim-setup.exe`、束を、入れるときと同じ並びで出す。DLL と EXE には VERSIONINFO（llvm-rc）を付ける。
- `nix build .#msi-windows`: wixl で作る per-machine の x64 MSI。
  - COM のキーは MSI のレジストリ行。
  - プロファイルとカテゴリーは `fluentim-setup.exe register`（deferred・no-impersonate）、入れた人の有効化は `enable`（deferred・impersonate）。外すときは逆をたどる（`disable` と `unregister`）。
  - ライセンスと帰属表示を `licenses\` に入れる。
- 検査:
  - `scripts/check-windows-tsf.sh`: 出力のファイル、読み込む DLL（システムの DLL だけ、通信の DLL なし）、公開する関数、VERSIONINFO、MSI の File・Registry・CustomAction の表。
  - `scripts/check-privacy.sh`: `crates/tsf` を範囲外のパスから外し、通信の API とファイルを書く API の検査に入れる。依存のソースは 2 つの対象で見つかった箇所の和で許可リストと比べる。
  - `scripts/vm/tsf-check.sh` と `scripts/vm/msi-check.sh`: VM で入れて、メモ帳と Edge に打って読み戻す。MSI は入れて、打って、外すまで（[windows-vm.md](windows-vm.md)）。
- 利用者向けの導入の文書: [windows-install.md](windows-install.md)（SmartScreen の警告を含む）。

計画:

- Rust（windows-rs）の `cdylib` で TSF のテキスト入力プロセッサーを作り、`fluentim-core` を動かす。VK を `fluentim_input::Key` に写す表（fcitx5 と同じキー）、入力の区切りごとに 1 つの composition、`ShiftStart` での部分確定（だめなら終了して始め直す）、表示属性プロバイダーでの下線、英字混じり、UTF-8 と UTF-16 の範囲の対応。
- プロセス内で安全に動かす: エンジンは有効化のあとに worker スレッドで遅れて開く、ggml を呼ぶ前に束を確かめる、`DllCanUnloadNow` で worker が動く間は DLL を残す、すべての COM の入口で unwind と MXCSR を守る。
- この段階では学習を切っておく（秘匿欄の門ができる前に覚えないため）。
- msitools の `wixl` で per-machine の x64 MSI を Nix で作る。COM のキーは MSI のレジストリ行、TSF のプロファイルとカテゴリーは Rust の登録 EXE（deferred・no-impersonate）で登録し、利用者ごとに有効にする。アンインストールでは逆をたどる。DLL には VERSIONINFO と版ごとのファイル名を付ける。
- Windows 版の秘匿・出所の検査、SSH からの自動の導入・登録・打鍵の確認、Windows の導入の文書（SmartScreen の警告を含む）。

### 済み: M004 — 候補・編集モード・config.txt（PR #10、main の b49657a）

1 つの PR にまとめる（ブランチ `windows-m004-candidates`）。できたもの:

- `crates/tsf` の `candidates`（Linux でテストする）: 候補の窓に出すもの（候補・選んでいる候補・その範囲の読み）と、fcitx5 と同じページ分け（9 行、選んでいる候補のページ、番号なし）。
- `tip::candidate`: 候補の窓。
  - `ITfCandidateListUIElement` を `ITfUIElementMgr` に渡し（`BeginUIElement`・`UpdateUIElement`・`EndUIElement`）、アプリが自分で描くと答えたとき（と `Show(FALSE)`）は窓を出さない。
  - 窓は文書の窓に owned な、非アクティブ（`WS_EX_NOACTIVATE`、`MA_NOACTIVATE`）・最前面のツールウィンドウ。編集セッションの中で選んでいる候補の文節の `GetTextExt` を取って、その下（場所がなければ上）に出す。上の行に範囲の読み（とページ）、その下に候補、選んでいる候補を強調。
  - クリックした候補を選ぶ（`Session::select_candidate`、確定しない）。
  - UI Automation では List で、AutomationId が `IME_Candidate_Window`、名前は選んでいる候補（窓の文字列）。
- オンとオフ: セッションの直接入力のスイッチと、スレッドの `GUID_COMPARTMENT_KEYBOARD_OPENCLOSE` を互いに合わせる。漢字キーは Windows が受けて compartment を切り替えるので、それに従う。有効化のときはオンにする。
- config.txt は M002 の共通 core がそのまま `%APPDATA%\fluentim\config.txt` から読む（変更なし）。VM で読み直しを確かめた。
- `scripts/vm/edit-check.sh`: VM のメモ帳と Edge で、候補の窓（UI Automation で見る）、クリック、編集モード、オンとオフのキー、config.txt を場面ごとに確かめる。`typing-spike-helper.ps1` の打つキーに Ctrl+J・Ctrl+K・矢印・Escape・半角/全角・漢字・無変換・変換・クリック・待ち・画面の保存を足した。
- 利用者向けの文書: [windows-usage.md](windows-usage.md)。

計画:

- 候補ウィンドウ: プロセス内の owned・非アクティブ・最前面のツールウィンドウを `ITfCandidateListUIElement` と `ITfUIElementMgr` の裏に置く。UIA の AutomationId は `IME_Candidate_Window`。
- Ctrl+J の選び直しと矢印キーの編集モードを、fcitx5 と同じキーと動きにする。
- `%APPDATA%\fluentim\config.txt` を共通 core で読む。
- SSH からの自動の確認と、Windows の使い方・設定の文書。

### 済み: M005 — 学習と秘匿欄の門（PR #11、main の fb4bc07）

1 つの PR にまとめる（ブランチ `windows-m005-learning`）。できたもの:

- `fluentim_mitsume::merge`（Linux でテストする）: 2 つの履歴のファイルを「ディスクの今 ＋（このプロセスの今 − 前に読んだ・書いたとき）」で合わせる。回数と選んだ回数は差を足し、最後に確定した時刻は新しい方（とその前後の読み）。入力履歴の文の番号は、このプロセスで足した文をディスクの文の後ろに並べ直す。ほかのプロセスが消した語は、このプロセスで覚え直していなければ消えたまま。
- `Learner::sync` と `Judge::sync_learned`: ファイルを読み、変わっていれば（またはこのプロセスで覚えていれば）ロックを取って読み直し、合わせたものを使い、ディスクと違うものを書く。書けなかったファイルは次に合わせ直す。学習を止めている間は読みも書きもしない。
- `LearnStore::lock`: 置き場の `.lock` の排他ロック（Unix は flock、Windows は LockFileEx。標準ライブラリの `File::try_lock`）。置き場の決まり（Unix の 0700・0600、Windows の継承しない DACL と広い利用者の拒否）はそのまま。worker の保存はこのロックの下で合わせて書く（Linux も同じ）。`JudgeWorker::sync` と `fluentim_core::sync_learning` ですぐに合わせる。
- `crates/tsf` の `field`（Linux でテストする）: 秘匿欄の判定。焦点の文脈がない、`KEYBOARD_DISABLED`・`EMPTYCONTEXT`、入力スコープ（`IS_PASSWORD`・`IS_PRIVATE`・`IS_NUMERIC_PASSWORD`・`IS_NUMERIC_PIN`・`IS_ALPHANUMERIC_PIN`・`IS_ALPHANUMERIC_PIN_SET`）、`ES_PASSWORD` の Edit、`TF_TMF_SECUREMODE`・`TF_TMF_CONSOLE`。キーボード無効・空の文脈ではキーを受け取らない。
- `tip::field`: 文脈の compartment・入力スコープ（同期の読み取りの編集セッション）・窓、プロセスの exe、AppContainer かどうかを読む。文脈が変わった最初のキーで判定し、セッションに渡す。AppContainer のプロセスでは学習を切る（`forbid_learning`）。有効化・焦点が来たとき・離れたとき・無効化のときに `sync_learning`。
- 既定の除外リスト（`DEFAULT_LOG_EXCLUDE`）に Windows の端末・コンソールとパスワード管理ソフトの exe の名前を足した（Linux の除外も同じ一覧）。
- `scripts/vm/learn-check.sh`: VM で学習・DACL・別のプロセスでの再読み込み・Edge のパスワード欄で覚えないことを確かめる。`typing-spike-helper.ps1` に打つ先 `edgepw` を足した。
- 文書: [windows-usage.md](windows-usage.md#学習)、[windows-install.md](windows-install.md)、[learning.md](learning.md)、[input-log.md](input-log.md)、[windows-vm.md](windows-vm.md)。

計画:

- 秘匿欄の判定: 焦点の文脈がない、焦点の文脈の `KEYBOARD_DISABLED`・`EMPTYCONTEXT` の compartment、入力スコープ（PASSWORD・PRIVATE・NUMERIC_PASSWORD・PIN など）、secure mode、`ES_PASSWORD` の Edit、コンソール、AppContainer、端末とパスワード管理ソフトの既定の除外リスト（exe の名前）。
- 学習を既定で有効にする。`%LOCALAPPDATA%\fluentim` の 1 組の学習ファイルを全アプリで共有し、保存のときは排他ロックの下で読み直して合わせてから書く。変わっていれば有効化のときに読み直し、焦点が外れたときと無効化のときに書き出す。AppContainer のアプリでは読みも書きもしない。合わせる処理は中立のコードに置き、Linux でテストする。
- VM で M002 の DACL の決まりを確かめる。SSH からの学習と秘匿欄の自動の確認、Windows の学習とファイルの文書。
- 最後に全体の合格条件 1〜6 を最終のビルドで確かめる（一致確認と VM での手の walkthrough を含む）。

## M001 で分かったこと

- **AVX-512 の経路**: 固定版の bridge の AVX-VNNI・AVX-512 VNNI のカーネルは、clang-cl では bridge のソースだけに `-fms-compatibility-version=19.28` を付けてコンパイルから外している（ソースは変えていない）。このため Windows 版は、AVX-512 を持つ CPU でも AVX2・FMA の経路で動く。一致確認はこの状態で通っている。
- **Rust**: 固定版の nixpkgs では `pkgsCross.x86_64-windows` の compiler-rt がビルドできない（`unknown type name 'xf_float'`）。公式の Rust（当時は 1.95.0）と `x86_64-pc-windows-msvc` の標準ライブラリを使っている。2026-12-28 からは、Linux の出力と devShell も含めて fenix から取り、版は `nix/rust-toolchain.nix` の 1 か所で決める。
- **打鍵の経路**: キーは WinBoat の RDP のセッション（セッション 2）に届く。スケジュールタスクはパスワードなしの `/it` で作り、毎回消す。スタートメニューが開いているとメモ帳を前に出せないので、自分のメモ帳の見えている点をクリックして前に出す。
- **アプリの種類**: Windows 11 のメモ帳は MSIX のパッケージ（AppContainer ではない）。Edge の本体はパッケージではなく AppContainer でもない（子プロセスの一部が AppContainer）。メモ帳が MSIX で仮想化されるため、M005 では学習ファイルの書き方（その場で書くか）を確かめる。
- **VM の操作の注意**: podman はホストのシェルから動かす。subuid の見えない環境（エージェントのシェルなど）から podman を動かすと、rootless の pause プロセスが uid 1 つで作られ、WinBoat のコンテナが nginx の Permission denied で起動と停止を繰り返す。直すには `podman system migrate`。詳しくは [windows-vm.md](windows-vm.md)。
- **秘匿検査**: コミット前の変更を持ったまま `scripts/check-privacy.sh` を走らせるときは `CHECK_PRIVACY_SCOPE=generated` を付ける。コミット済みの状態では厳しい形のまま走らせる。

## M003 で分かったこと

- **打鍵の結果は Linux と同じ**: `kinouwindowsnoapudeto-towositanode`、Enter、`saikidousimasu`、Backspace 3 回、Enter を打つと、VM のメモ帳の結果は、同じキーを同じ間合いで Linux の `Session` に渡した結果と同じだった（英語の判定と、最後の Enter のあとに 〔ま〕 が残る振る舞いも同じ）。
- **TSF の読み込み先**: `TF_IPPMF_FORSESSION` で入力方式を切り替えると、メモ帳のほかに explorer・SearchHost・mmc にも DLL が読み込まれた。読み込まれた DLL と、エンジンが開いた辞書は、そのプロセスが終わるまで消せも上書きもできない。このため、エンジンは焦点の来たスレッドでだけ開くようにし、開発中の配置はビルドごとのフォルダーにし、MSI の DLL の名前には版を入れた。
- **登録の後始末**: `ITfInputProcessorProfileMgr::UnregisterProfile` と `ITfCategoryMgr::UnregisterCategory` のあとも、`HKLM\SOFTWARE\Microsoft\CTF\TIP\{CLSID}` の下に空のキーが残った。`unregister` はそのキーを丸ごと消す。
- **wixl 0.106**:
  - deferred・no-impersonate の EXE の custom action と perMachine は使える。
  - `Impersonate` を書かない deferred の custom action は no-impersonate になる。
  - `MajorUpgrade` の `RemoveExistingProducts` は新しい版の登録のあとに並ぶので、`Sequence="1450"`（InstallValidate の後）で前に出している。
  - 固定版 nixpkgs の msitools は binary cache になく、ソースからのビルドでは msibuild のテストが落ちるので、テストを外して wixl だけを使う。
- **`ShiftStart`**: メモ帳と Edge で、確定の途中も Enter のあとも、読み戻した本文は Linux と同じだった。ただ、`ShiftStart` が通ったのか、終了して始め直す方に回ったのかは外からは見分けていない。
- **bridge の公開する関数**: 固定版 mitsume-ggml の bridge は `mitsume_ggml_*` の 8 つの関数を DLL から公開する（ソースは変えないので、そのまま検査の許可に入れた）。

## M004 で分かったこと

- **漢字キー**: 日本語のキーボード配列では、漢字キー（`VK_KANJI`）は TIP のキーのシンクに届かず、Windows が開閉の compartment を切り替える。compartment に従うようにして、漢字キーでもオンとオフが切り替わるようになった。半角/全角キー（`VK_OEM_AUTO`）・無変換キー・変換キーはキーのシンクに届き、表のとおりに動いた。
- **タスクバーの表示**: 開閉の compartment を合わせても、タスクバーには「あ」「A」が出ず、言語の「日本」だけだった。入力モードの表示には言語バーの項目（`GUID_LBI_INPUTMODE`、`TF_LBI_STYLE_SHOWNINTRAY`）が要った。2026-12-20 に、スレッドごとにその項目を足し、アイコンを GDI で描いて（「あ」「A」、タスクバーのテーマの色）出すようにした（`crates/tsf/src/tip/indicator.rs`）。
- **UI Automation の木**: owned な窓は、UI Automation ではデスクトップの直下ではなく、持ち主の窓の子に並ぶ。確認の台本は両方を探す。
- **BackSpace の編集モード**: 普段の入力では最後の文節はいつも保留（〔 〕）なので、BackSpace は 1 打鍵を消す。編集モードには候補の窓の BackSpace から入る（Linux 版と同じ機械の決まり）。
- **読点と 〔 〕**: `comma = attach`（既定）でも、`kyouha,kinou` の 「今日は、」 は判定で確定した。config.txt の確認には、何も確定しなくなる `threshold_nats = 1000` を使っている。

## M005 で分かったこと

- **入力スコープの読み方**: `ITfContext::GetProperty(GUID_PROP_INPUTSCOPE)` は E_FAIL を返す。入力スコープはアプリのプロパティで、`GetAppProperty` で取る。メモ帳はそのプロパティの値の読み出し（`GetValue`）が E_FAIL で、スコープを出さない（スコープなしとして扱う）。Edge の textarea は `IS_DEFAULT`。
- **Edge のパスワード欄**: 文脈はキーボード無効（`KEYBOARD_DISABLED`）・空の文脈（`EMPTYCONTEXT`）で、入力スコープは `IS_PRIVATE`。それでもキーは TIP に届き、合わせる前は候補の窓に打った文字が出ていた。キーボード無効・空の文脈ではキーを受け取らずにアプリへ渡すようにした（学習の門は別に、どの事実でも秘密の欄として閉じる）。
- **MSIX のメモ帳と学習ファイル**: パッケージのメモ帳が書いた学習ファイルは仮想化されず、`%LOCALAPPDATA%\fluentim\learn` にそのまま置かれた（後から開いた Edge がそれを読んで同じ変換になった）。
- **置き場の DACL**: fluentim が作った置き場は継承しない DACL で、使う人と SYSTEM だけ。`history.tsv` は置き場から継承して同じ 2 つ。ロックのファイル `.lock`（空）も置き場に作る。
- **合わせ方**: 学習を止めている間は、ファイルを読みも書きもしない（Linux 版と同じ）。焦点が動いたときは読むだけで、ほかのプロセスが書いた分か、このプロセスで覚えた分があるときだけ、ロックを取って読み直してから合わせて書く。

## まだ分からないこと

- 静的にリンクした Microsoft の CRT に、インストーラーで帰属表示が要るか（インストーラーの段階で確かめる）。
- `ShiftStart` が通っているのか、終了して始め直す方に回っているのか（M003 では結果の本文だけを確かめた）。
- 候補の窓の左右の矢印（範囲の伸び縮み）と、ページが 2 つ以上あるときの見え方（VM では確かめていない）。
- 候補を自分で描くアプリ（UI-less）と、画面の読み上げソフトでの候補の窓の振る舞い。
- 高い DPI（拡大 125% 以上）での候補の窓の大きさと位置（VM は 100%）。
- 既定の除外リストの exe の名前は、各ソフトの配布物では確かめていない。Win32 の `ES_PASSWORD` の Edit・コンソール・セキュアモード・AppContainer のアプリで判定がどう効くかは、VM では確かめていない（判定の組み合わせは Linux のテストで確かめた）。
- 通常のプロファイルでの `%LOCALAPPDATA%` の既定の ACL（M002・M005）。
- プロセスごとのエンジンのメモリーと読み込みの時間（157 MB の辞書を map し、約 20 MB の重みをプロセスごとに写す）。アプリが落ちる、読み込めない、学習できないと分かったら、変換を別のプロセスに移すかを所有者が決める。
