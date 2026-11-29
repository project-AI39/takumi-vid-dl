# cli-progress-display Specification

## Purpose

CLI の起動処理を、フルスクリーンではない小さな端末画面で状態行・進捗バー・簡潔なログとして表示する。長時間の取得中も画面が止まって見えないように継続的に更新する。

## Requirements

### Requirement: コンパクトな進捗画面

引数を付けて起動した場合の TTY 表示では、システムは起動処理中、1つの Ratatui パネルにバナー、`Bootstrap` / `Runtime` / `Status` を表示しなければならない（SHALL）。パネルは白い二重線枠とセクション区切りを持ち、幅 144 文字とターミナルに依存しない独自背景色でカード状に表示しなければならない（SHALL）。このパネル表示では全画面描画、raw mode、alternate screen、`Terminal::clear()`、全画面クリアは使ってはならない（SHALL NOT）。パーセント表示は bootstrap の進捗表示に限り禁止し、ダウンロード行のパーセントは `yt-dlp Output` エリアに表示してよい（SHALL NOT / SHALL）。引数なしで stdout が端末の場合はこのパネルを表示せず、`tui-wizard` のフル画面 UI を使用しなければならない（SHALL）。

#### Scenario: 起動直後の表示

- **WHEN** 引数を付けて CLI を起動する
- **THEN** 実行開始行は残ったまま、その下にバナーと `Bootstrap` セクションを持つパネルが表示される

#### Scenario: バナー

- **WHEN** 引数を付けて CLI を起動する
- **THEN** パネル上部にブランド名・タグライン・バージョンが表示される

#### Scenario: 取得中の表示

- **WHEN** runtime ZIP の取得が始まる
- **THEN** 該当段階に braille スピナーが表示され、完了まで作業中を示す

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** パネルを出さず、段階行と結果だけを出力する

#### Scenario: フル画面 UI への切り替え

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** このパネルは表示されず、フル画面 UI が表示される

### Requirement: 取得中の継続的な更新

システムは現在の進捗状態を共有し、bootstrap の段階については状態変化とスピナーフレーム以外でパネルを再描画してはならない（SHALL NOT）。`yt-dlp Output` エリアは yt-dlp の行が届くたびに再描画してよい（SHALL）。段階の順序は単一の順序管理者が保持し、同期処理は描画を止めない境界で実行しなければならない（SHALL）。bootstrap のバイト進捗とパーセントは表示してはならない（SHALL NOT）。`Runtime` と `Status` は bootstrap 完了時に一度だけ状態へ公開しなければならない（SHALL）。

#### Scenario: 大きな ZIP の取得

- **WHEN** runtime ZIP の取得が続く
- **THEN** 該当段階のスピナーが回転し続け、取得完了時に状態が完了へ変わる

#### Scenario: 同じ表示値の progress

- **WHEN** 同一段階で同一の状態更新が複数回届く
- **THEN** パネルの段階状態は再描画されず、スピナーのみが更新される

#### Scenario: 表示内容の変化

- **WHEN** 新しい段階の実行が始まる
- **THEN** パネル内の該当段階が実行中に変わり、スピナーがその段階へ移る

#### Scenario: イベント待ち

- **WHEN** 新しい状態更新も完了も届かない
- **THEN** パネルの段階状態は変わらず、スピナーのみが継続する

#### Scenario: 同期処理中のスピナー

- **WHEN** ZIP のハッシュ計算・展開・ファイルコピー・バージョン確認のような同期処理が走る
- **THEN** UI は独立した task でスピナーを継続し、処理完了まで表示が凍らない

#### Scenario: 完了時の最終 Progress

- **WHEN** ダウンロードが完了する
- **THEN** 該当段階が成功状態へ変わり、スピナーが確定記号へ置き換わる

#### Scenario: タスク完了時の残イベント

- **WHEN** タスク完了と未反映の状態更新が同時に存在する
- **THEN** 最新の状態を描画してからパネルを確定し、最後の段階結果が欠けない

### Requirement: 状態と結果の表示

システムは各段階について、未着手・実行中・成功・失敗・スキップを `Bootstrap` セクションで区別して表示しなければならない（SHALL）。失敗時は段階名と理由をパネル内に表示する。`Runtime` セクションは platform、runtime directory、Node.js、FFmpeg、ffprobe、yt-dlp の値をラベル付きで表示しなければならない（SHALL）。長い値はパネル幅に収まるよう整形してよい。FFmpeg / ffprobe の値は ` Copyright` 以降を省いて表示しなければならない（SHALL）。`Status` は成功時には `READY`、失敗時には `FAILED` を表示し、段階数・スキップ数・経過時間を表示しなければならない（SHALL）。完了段階数は段階集合から算出し、表示行数を超えてはならない（SHALL NOT）。失敗時に未実行の段階は `wait` ではなく未実行として表示し、完了段階数に算入してはならない（SHALL NOT）。失敗時も `Runtime` には取得済みの値を表示しなければならない（SHALL）。

#### Scenario: yt-dlp 取得の失敗

- **WHEN** yt-dlp の取得が失敗する
- **THEN** パネル内の yt-dlp 段階が失敗状態になり、理由が表示され、`Status` が `FAILED` になる

#### Scenario: スキップされた段階

- **WHEN** runtime と yt-dlp が最新のためダウンロード段階が実行されない
- **THEN** それらの段階は実行時に `skip` 状態となり、`Status` の完了段階数に算入される

#### Scenario: 完了段階数の整合

- **WHEN** 全段階が完了する
- **THEN** `Status` の分母は段階集合の件数と一致し、表示されない段階が加算されない

#### Scenario: 失敗時の未実行段階

- **WHEN** 途中の段階が失敗して後続の段階が実行されない
- **THEN** 後続の段階は `wait` ではなく未実行として表示され、完了段階数に加算されない

#### Scenario: 失敗時の部分 Result

- **WHEN** 失敗するまでに platform や version 行が取得できている
- **THEN** 確定したパネルの `Runtime` セクションに取得済みの値が改行付きで表示される

#### Scenario: 最終行の出力

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 確定したパネルの `Runtime` セクションに各値が改行付きで表示される

### Requirement: 終了時の端末復元

引数を付けて起動した場合の compact panel 表示では、システムは起動処理中に端末モードを変更してはならない（SHALL NOT）。完了時は最終状態を確認し、スピナーを確定記号へ置き換えてから、`Runtime` と `Status` を含む最終パネルを1回描画しなければならない（SHALL）。エラーが発生した場合も完了状態を公開し、UI を終了させなければならない（SHALL）。失敗時は fail-fast を維持し、後続段階を実行せずに一時成果物を削除しなければならない（SHALL）。最後の出力を改行で終わらせ、シェルプロンプトが出力と連結してはならない（SHALL NOT）。実行開始行とシェルプロンプトを消去または上書きしてはならない（SHALL NOT）。引数なし TTY のフル画面 UI では alternate screen と raw mode を使用し、終了時に端末状態を復元しなければならない（SHALL）。

#### Scenario: 完了状態の公開

- **WHEN** bootstrap 処理が成功または失敗で終える
- **THEN** 結果またはエラー理由と `finished` が同じ状態更新で公開される

#### Scenario: 正常終了後

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** スピナーは残らず、バナー・`Bootstrap`・`Runtime`・`Status` を含む確定パネルが表示される

#### Scenario: エラー終了後

- **WHEN** bootstrap の途中で回復不能なエラーが起きる
- **THEN** 失敗状態とエラー理由がパネルに表示され、UI は終了してプロンプトに戻る

#### Scenario: 失敗時のクリーンアップ

- **WHEN** ダウンロード済みの一時ファイルや展開ディレクトリが存在する状態で後続の段階が失敗する
- **THEN** それらの一時成果物が削除され、作業ディレクトリに残らない

#### Scenario: fail-fast の維持

- **WHEN** ある段階が失敗する
- **THEN** それ以降の段階は実行されず、失敗状態が確定して処理が終了する

#### Scenario: プロンプトの保持

- **WHEN** 実行が終了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトがそのまま表示される

#### Scenario: 余分な空白の除去

- **WHEN** パネル行が最終行より長い
- **THEN** パネルは確定表示へ上書きされ、行末に余分な空白や空行が残らない

#### Scenario: フル画面 UI 後の端末復元

- **WHEN** 引数なし TTY のフル画面 UI が終了する
- **THEN** alternate screen と raw mode が解除され、シェルプロンプトがそのまま表示される

### Requirement: ダッシュボード風の視覚デザイン

システムは暗いパネル背景に対して、白の二重線枠と明るいゴールドの見出し、明るいグリーンの成功、明るいイエローの実行中、明るいレッドの失敗、明るいグレーの補助情報を使い、コントラストを確保しなければならない（SHALL）。白い枠線に対して、値とガイド記号は 24bit の明るいマゼンタ `\x1b[38;2;255;140;220m` で示し、白とマゼンタの階層を保たなければならない（SHALL）。成功・失敗・待機・完了はそれぞれ `✓` / `✗` / `·` / `●` で示し、実行中は braille スピナー `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏` を使わなければならない（SHALL）。ステータスバッジは背景色付きで表示し、`Bootstrap` 行の左にはアクセント縞 `▎`、Runtime 行にはガイド記号 `→ ` を付けなければならない（SHALL）。`Status` には `▰` / `▱` の段階メーターを表示しなければならない（SHALL）。1文字幅の記号と UTF-8 規格内のボックスドローイング文字のみを使い、それ以外の独自グリフは使ってはならない（SHALL NOT）。

#### Scenario: 段階の状態表示

- **WHEN** 段階が成功または失敗する
- **THEN** 該当行に `✓` または `✗` が対応する色で表示される

#### Scenario: 実行中の表示

- **WHEN** 段階が実行中である
- **THEN** braille スピナーがフレームごとに変化し、完了時に確定記号へ置き換わる

#### Scenario: 余白と整列

- **WHEN** パネルが描画される
- **THEN** 枠と本文の間に1文字の余白があり、Result のラベルが固定幅で整列している

#### Scenario: バッジとメーター

- **WHEN** 段階が完了する
- **THEN** バッジが背景色付きで表示され、Status の段階メーターが完了数だけ埋まる

### Requirement: 段階状態の単一情報源

システムは実行対象の段階集合を1箇所で定義し、実行順・表示順・完了段階数のすべてをその集合から導かなければならない（SHALL）。集合に含まれない段階は表示もカウントもしてはならない（SHALL NOT）。

#### Scenario: 段階を追加する

- **WHEN** bootstrap に新しい段階が追加される
- **THEN** 実行・表示・集計は同じ定義を参照し、表示行と完了段階数が一致する

#### Scenario: 未登録の段階

- **WHEN** 定義にない段階名が処理側で発生する
- **THEN** UI はその段階を表示せず、Status の分母にも加えない

### Requirement: 非 TTY の状態駆動出力

標準出力が端末ではない場合、システムは共有状態から段階の完了・失敗・最終結果を通常の行として出力しなければならない（SHALL）。Ratatui パネル、ANSI エスケープ、カーソル移動、スピナーは使ってはならない（SHALL NOT）。

#### Scenario: 段階の完了行

- **WHEN** 段階が成功状態へ遷移する
- **THEN** `ok - <段階名>` が1行出力される

#### Scenario: 段階の失敗行

- **WHEN** 段階が失敗状態へ遷移する
- **THEN** 段階名と理由が1行出力される

#### Scenario: 未実行段階の行

- **WHEN** 段階が未実行（halt）の状態である
- **THEN** その段階の行は出力されない

#### Scenario: 失敗時の最終結果

- **WHEN** エラーが発生して完了状態が公開される
- **THEN** 取得済みの Runtime 行だけが改行付きで出力される

#### Scenario: 最終結果

- **WHEN** 完了状態が公開される
- **THEN** Runtime セクションの各行が改行付きで出力され、ANSI エスケープと bare CR は含まれない

### Requirement: 段階状態の公開順序

システムは各段階について、実行開始を示す状態を公開してから成功・失敗・スキップのいずれかの確定状態を公開しなければならない（SHALL）。1つの段階につき確定状態は1回だけ公開しなければならない（SHALL NOT）。

#### Scenario: 実行中から確定への遷移

- **WHEN** ある段階が実行を開始して完了する
- **THEN** その段階の状態は実行中→確定の順で公開される

#### Scenario: 確定状態の単一公開

- **WHEN** ある段階が完了する
- **THEN** 確定状態は1回だけ公開され、重複して公開されない

### Requirement: 完了状態での UI 終了

システムは共有状態が完了を示すとき、描画ループを継続せずに終了しなければならない（SHALL）。完了状態は成功・失敗のどちらでも公開されなければならない（SHALL）。

#### Scenario: 成功時の UI 終了

- **WHEN** bootstrap が成功して完了状態が公開される
- **THEN** 最終パネルを描画した後に描画ループが終了する

#### Scenario: 失敗時の UI 終了

- **WHEN** bootstrap が失敗して完了状態が公開される
- **THEN** 失敗を含む最終パネルを描画した後に描画ループが終了する

### Requirement: 結果行のバージョン保持

システムはバージョン確認で得た値を Runtime セクションへラベル付きで追加し、後続の段階が失敗した場合もその値を保持しなければならない（SHALL）。

#### Scenario: 失敗時のバージョン行

- **WHEN** バージョン値が得られた後に後続の段階が失敗する
- **THEN** 確定した Runtime セクションに取得済みのバージョン行が残る

### Requirement: ダウンロード表示セクションの追加

システムは bootstrap の `Status` に続けて、同じ Ratatui パネル内に `yt-dlp Command` / `yt-dlp Output` / `Download Status` をこの順で追加しなければならない（SHALL）。`yt-dlp Output` は行の増加に応じて最大10描画行まで伸び、古い行から捨てる。`Download Status` は stderr 行を警告／エラーとして最大10描画行まで色付きで蓄積し、最後にラベルを置く。切り詰め、端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は禁止し（SHALL NOT）、bootstrap の `Bootstrap` / `Runtime` / `Status` は変更しない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** 同じパネルの Status 直下に yt-dlp Command セクションが追加され、続いて yt-dlp Output と Download Status が表示される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** Download の末尾10描画行が更新され、折り返しを合わせて古い描画行から捨てられる

#### Scenario: 長い行の折り返し

- **WHEN** yt-dlp の行が本文幅を超える
- **THEN** 複数行に折り返されて全文が表示され、`…` による切り詰めは行われない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap の Progress / Result / Summary は再描画されず、Download エリアのみが更新される

#### Scenario: 端末モードの不変

- **WHEN** ダウンロード表示が行われる
- **THEN** raw mode、alternate screen、全画面クリアは使われず、実行開始行とシェルプロンプトは保持される

#### Scenario: bootstrap 段階集合の不変

- **WHEN** ダウンロードセクションが表示される
- **THEN** Bootstrap の段階は bootstrap の8つのままで、Status の分母も8のままである

#### Scenario: 非 TTY でのセクション表現

- **WHEN** 標準出力が端末ではない
- **THEN** パネルは出さず、yt-dlp Command / yt-dlp Output の全行 / Download Status が通常行として順に出力される

#### Scenario: 警告とエラーの蓄積

- **WHEN** stderr 行が届く
- **THEN** Download Status に古い順で最大10描画行まで追加され、Error は赤、Warning は黄で表示され、最後に状態マーク付きの最終ラベルが残る
