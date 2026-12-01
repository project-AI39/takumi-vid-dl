# Spec Delta

## MODIFIED Requirements

### Requirement: コンパクトな進捗画面

引数の有無と TTY の有無にかかわらず、システムは追記行のみの表示を行わなければならない（SHALL）。表示は ASCII 文字で構成し、`--- [ NAME ] ---...` 形式のセクション見出し、`CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグ付き行、Runtime の値、ダウンロード結果をこの順に出力しなければならない（SHALL）。全画面描画、raw mode、alternate screen、`Terminal::clear()`、全画面クリア、ANSI エスケープ、カーソル移動、罫線文字、特殊グリフ、スピナー、フル画面 UI への切替は使ってはならない（SHALL NOT）。bootstrap のバイト進捗とパーセントは表示してはならない（SHALL NOT）。ダウンロード行のパーセントは yt-dlp の出力として表示してよい（SHALL）。

#### Scenario: 起動直後の表示

- **WHEN** CLI を起動する
- **THEN** 実行開始行は残ったまま、その下にバナーと `PREFLIGHT` セクションが順に追記される

#### Scenario: バナー

- **WHEN** CLI を起動する
- **THEN** バナーにブランド名・バージョン・モード・起動時刻が表示される

#### Scenario: 取得中の表示

- **WHEN** いずれかの段階が確定する
- **THEN** `CHK` タグ付きの行が1行追加され、スピナーや再描画は行われない

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** 同じ追記行が出力され、ANSI エスケープやカーソル移動は含まれない

#### Scenario: フル画面 UI への切り替え

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** フル画面 UI へ切り替わらず、引数あり時と同じ ASCII 追記行が出力される

### Requirement: 状態と結果の表示

システムは各段階について成功と失敗の確定行を `CHK` タグ付きで表示し、未着手・実行中・スキップ・未実行の段階は行を出さなければならない（SHALL）。失敗時は段階名と理由を次の行に表示する。`Runtime` 行は platform、runtime dir、yt-dlp dir、Node.js、FFmpeg、ffprobe、yt-dlp の値をラベル付きで表示しなければならない（SHALL）。FFmpeg / ffprobe の値は ` Copyright` 以降を省いて表示しなければならない（SHALL）。最終行は `RES` 行の status に成功時 `OK`、非ゼロ終了時 `ERROR`、警告のみ時 `WARN`、bootstrap 失敗時 `FAILED` を表示し、finished 時刻を表示しなければならない（SHALL）。完了段階数・スキップ数・経過時間は表示してはならない（SHALL NOT）。値に含まれる非 ASCII 文字は変更してはならない（SHALL NOT）。

#### Scenario: yt-dlp 取得の失敗

- **WHEN** yt-dlp の取得が失敗する
- **THEN** yt-dlp 段階の行が `[ ERROR ]` マーカーと理由の次の行を含み、最終行の status が `FAILED` になる

#### Scenario: スキップされた段階

- **WHEN** runtime と yt-dlp が最新のためダウンロード段階が実行されない
- **THEN** それらの段階は `CHK` 行を出さず、後続の段階が続行される

#### Scenario: 完了段階数の整合

- **WHEN** bootstrap の全段階が成功する
- **THEN** 成功した段階の `CHK` 行が段階集合で定義された順序どおりに1行ずつ出力される

#### Scenario: 失敗時の未実行段階

- **WHEN** 途中の段階が失敗して後続の段階が実行されない
- **THEN** 後続の段階は `CHK` 行を出さず、失敗した段階より前の行だけが残る

#### Scenario: 失敗時の部分 Result

- **WHEN** 失敗するまでに platform や version 行が取得できている
- **THEN** 取得済みの `Runtime` 行が出力される

#### Scenario: 最終行の出力

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** `Runtime` 行に続いて `RES  | status         : OK     finished: <時刻>` が出力される

### Requirement: 終了時の端末復元

引数を付けて起動した場合の ASCII 追記行表示では、システムは起動処理中に端末モードを変更してはならない（SHALL NOT）。引数なし TTY でも同様に端末モードを変更せず、同じ追記行を出力しなければならない（SHALL）。完了時は最終状態を確認し、スピナーを出さずに最終行を追記しなければならない（SHALL）。エラーが発生した場合も完了状態を公開し、描画ループを終了させなければならない（SHALL）。失敗時は fail-fast を維持し、後続段階を実行せずに一時成果物を削除しなければならない（SHALL）。最後の出力を改行で終らせ、シェルプロンプトが出力と連結してはならない（SHALL NOT）。実行開始行とシェルプロンプトを消去または上書きしてはならない（SHALL NOT）。

#### Scenario: 完了状態の公開

- **WHEN** bootstrap 処理が成功または失敗で終える
- **THEN** 結果またはエラー理由と完了状態が同じ状態更新で公開される

#### Scenario: 正常終了後

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** スピナーは残らず、バナー・段階行・`Runtime` 行・最終行が出力される

#### Scenario: エラー終了後

- **WHEN** bootstrap の途中で回復不能なエラーが起きる
- **THEN** 失敗内容が出力され、描画ループが終了してプロンプトに戻る

#### Scenario: 失敗時のクリーンアップ

- **WHEN** ダウンロード済みの一時ファイルや展開ディレクトリが存在する状態で後続の段階が失敗する
- **THEN** それらの一時成果物が削除され、作業ディレクトリに残らない

#### Scenario: fail-fast の維持

- **WHEN** ある段階が失敗する
- **THEN** それ以降の段階が実行されず、失敗状態が確定して処理が終了する

#### Scenario: プロンプトの保持

- **WHEN** 実行が終了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトがそのまま表示される

#### Scenario: 余分な空白の除去

- **WHEN** 出力行に不要な末尾空白がある
- **THEN** 行末の余分な空白や空行が残らない

#### Scenario: フル画面 UI 後の端末復元

- **WHEN** 引数なしで stdout が端末の状態で完了する
- **THEN** alternate screen と raw mode は使われず、シェルプロンプトがそのまま表示される

### Requirement: 完了状態での UI 終了

システムは共有状態が完了を示すとき、描画ループを継続せずに終了しなければならない（SHALL）。完了状態は成功・失敗のどちらでも公開されなければならない（SHALL）。最終行と 80 文字の `=` フッターを追記した後に描画ループを終了しなければならない（SHALL）。

#### Scenario: 成功時の UI 終了

- **WHEN** bootstrap が成功して完了状態が公開される
- **THEN** バナー・段階行・`Runtime` 行・`RESULT` 行・フッターを出力した後に描画ループが終了する

#### Scenario: 失敗時の UI 終了

- **WHEN** bootstrap が失敗して完了状態が公開される
- **THEN** 失敗理由を含む `RESULT` 行とフッターを出力した後に描画ループが終了する

### Requirement: ダウンロード表示セクションの追加

システムは `Runtime` セクションの後に、`COMMAND` / `LOG` / `RESULT` の順で ASCII 追記行を出力しなければならない（SHALL）。`LOG` は yt-dlp の行を解析せず到着順にすべて出力し、`LOG  | output` のタグ付き行として字下げしなければならない（SHALL）。`RESULT` は `RES` 行で status と finished 時刻を表示しなければならない（SHALL）。再描画、端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は禁止し（SHALL NOT）、bootstrap の段階行・`Runtime` 行は変更しない（SHALL NOT）。yt-dlp の出力行は UTF-8 のまま変更してはならない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** `--- [ RUNTIME ] ---` の後に `--- [ COMMAND ] ---` とコマンド行、`--- [ LOG ] ---`、最後に `--- [ RESULT ] ---` が出力される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** `LOG  | output : `  prefix 付きで1行追加され、既存の行は上書きされない

#### Scenario: 長い行の折り返し

- **WHEN** yt-dlp の行が80文字を超える
- **THEN** 折り返さず1行として出力され、`…` による切り詰めは行われない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap の段階行・`Runtime` 行は再出力されない

#### Scenario: 端末モードの不変

- **WHEN** ダウンロード表示が行われる
- **THEN** raw mode、alternate screen、全画面クリアは使われず、実行開始行とシェルプロンプトは保持される

#### Scenario: bootstrap 段階集合の不変

- **WHEN** ダウンロードセクションが表示される
- **THEN** Bootstrap の段階は bootstrap の8つのままである

#### Scenario: 非 TTY でのセクション表現

- **WHEN** 標準出力が端末ではない
- **THEN** 同じ順序でコマンド行・ログ行・状態行が通常行として出力される

#### Scenario: 警告とエラーの蓄積

- **WHEN** stderr 行が届く
- **THEN** `LOG  | output : ` prefix 付きで到着順に出力され、最後に最終ラベルが残る

### Requirement: ASCII の表示とレイアウト

アプリ側が生成する出力行は ASCII 文字だけで構成しなければならない（SHALL）。セクション見出しは `--- [ NAME ] ` と `-` の反復で 80 文字に揃えなければならない（SHALL）。`CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグと `|` で列を揃えなければならない（SHALL）。`[ OK ]` / `[ ERROR ]` の確定マーカーを段階行の末尾に表示しなければならない（SHALL）。ANSI エスケープ、カーソル移動、罫線文字、特殊グリフ、スピナー、ドットリーダーは使ってはならない（SHALL NOT）。

#### Scenario: ASCII のみの行

- **WHEN** CLI を起動する
- **THEN** アプリ側が出力する行には ASCII 以外の文字と ANSI エスケープが含まれない

#### Scenario: ASCII の枠と見出し

- **WHEN** CLI を起動する
- **THEN** `--- [ PREFLIGHT ] ---...` 形式の見出しと `CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグ付き行が出力される

#### Scenario: 整列とメーター

- **WHEN** bootstrap が完了する
- **THEN** `Runtime` 行と段階行が `|` で整列し、段階行の末尾に `[ OK ]` / `[ ERROR ]` が表示される

#### Scenario: 結果ラベル

- **WHEN** yt-dlp が警告のみで成功する、または非ゼロで終了する
- **THEN** `RESULT` 行に `OK` / `WARN` / `ERROR` の ASCII ラベルが表示される
