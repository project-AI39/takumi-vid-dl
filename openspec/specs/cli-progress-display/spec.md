# cli-progress-display Specification

## Purpose

CLI の起動処理を、フルスクリーンではない小さな端末画面で状態行・進捗バー・簡潔なログとして表示する。長時間の取得中も画面が止まって見えないように継続的に更新する。

## Requirements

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

### Requirement: 取得中の継続的な更新

システムは現在の進捗状態を共有し、段階の確定時にのみ行を追記しなければならない（SHALL）。スピナー、パネル再描画、同一状態での再出力は行ってはならない（SHALL NOT）。段階の順序は単一の順序管理者が保持し、同期処理は描画を止めない境界で実行しなければならない（SHALL）。bootstrap のバイト進捗とパーセントは表示してはならない（SHALL NOT）。`Runtime` と `Status` は bootstrap 完了時に一度だけ状態へ公開しなければならない（SHALL）。

#### Scenario: 大きな ZIP の取得

- **WHEN** runtime ZIP の取得が続く
- **THEN** その段階は確定まで行を出さず、完了時に1行だけ追記される

#### Scenario: 同じ表示値の progress

- **WHEN** 同一段階で同一の状態更新が複数回届く
- **THEN** 同じ行が二重に出力されない

#### Scenario: 表示内容の変化

- **WHEN** 新しい段階の実行が始まる
- **THEN** その段階の確定行が出力順に追記される

#### Scenario: イベント待ち

- **WHEN** 新しい状態更新も完了も届かない
- **THEN** 追加行は出ず、プロセスは待機を続ける

#### Scenario: 同期処理中のスピナー

- **WHEN** ZIP のハッシュ計算・展開・ファイルコピー・バージョン確認のような同期処理が走る
- **THEN** スピナーなしで処理が続き、完了時に確定行が追記される

#### Scenario: 完了時の最終 Progress

- **WHEN** ダウンロードが完了する
- **THEN** 該当段階の行が ASCII の確定マーカーで追記される

#### Scenario: タスク完了時の残イベント

- **WHEN** タスク完了と未反映の状態更新が同時に存在する
- **THEN** 最新の状態まで出力してから終了し、最後の段階結果が欠けない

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

### Requirement: 段階状態の単一情報源

システムは実行対象の段階集合を1箇所で定義し、実行順・表示順・完了段階数のすべてをその集合から導かなければならない（SHALL）。集合に含まれない段階は表示もカウントもしてはならない（SHALL NOT）。

#### Scenario: 段階を追加する

- **WHEN** bootstrap に新しい段階が追加される
- **THEN** 実行・表示・集計は同じ定義を参照し、表示行と完了段階数が一致する

#### Scenario: 未登録の段階

- **WHEN** 定義にない段階名が処理側で発生する
- **THEN** UI はその段階を表示せず、Status の分母にも加えない

### Requirement: 非 TTY の状態駆動出力

標準出力が端末ではない場合も、システムは TTY と同じダッシュボード表示を出力しなければならない（SHALL）。Ratatui パネル、ANSI エスケープ、カーソル移動、スピナーは使ってはならない（SHALL NOT）。

#### Scenario: 段階の完了行

- **WHEN** 段階が成功状態へ遷移する
- **THEN** `CHK` タグ付きの完了行が1行出力される

#### Scenario: 段階の失敗行

- **WHEN** 段階が失敗状態へ遷移する
- **THEN** `CHK` タグ付きの失敗行が1行出力される

#### Scenario: 未実行段階の行

- **WHEN** 段階が未実行（halt）の状態である
- **THEN** その段階の行は出力されない

#### Scenario: 失敗時の最終結果

- **WHEN** エラーが発生して完了状態が公開される
- **THEN** 取得済みの Runtime 行だけが改行付きで出力される

#### Scenario: 最終結果

- **WHEN** 完了状態が公開される
- **THEN** Runtime 行が改行付きで出力され、ANSI エスケープと bare CR は含まれない

### Requirement: 段階状態の公開順序

システムは各段階について、実行開始を示す状態を公開してから成功・失敗・スキップのいずれかの確定状態を公開しなければならない（SHALL）。1つの段階につき確定状態は1回だけ公開しなければならない（SHALL NOT）。

#### Scenario: 実行中から確定への遷移

- **WHEN** ある段階が実行を開始して完了する
- **THEN** その段階の状態は実行中→確定の順で公開される

#### Scenario: 確定状態の単一公開

- **WHEN** ある段階が完了する
- **THEN** 確定状態は1回だけ公開され、重複して公開されない

### Requirement: 完了状態での UI 終了

システムは共有状態が完了を示すとき、描画ループを継続せずに終了しなければならない（SHALL）。完了状態は成功・失敗のどちらでも公開されなければならない（SHALL）。最終行と 80 文字の `=` フッターを追記した後に描画ループを終了しなければならない（SHALL）。

#### Scenario: 成功時の UI 終了

- **WHEN** bootstrap が成功して完了状態が公開される
- **THEN** バナー・段階行・`Runtime` 行・`RESULT` 行・フッターを出力した後に描画ループが終了する

#### Scenario: 失敗時の UI 終了

- **WHEN** bootstrap が失敗して完了状態が公開される
- **THEN** 失敗理由を含む `RESULT` 行とフッターを出力した後に描画ループが終了する

### Requirement: 結果行のバージョン保持

システムはバージョン確認で得た値を Runtime セクションへラベル付きで追加し、後続の段階が失敗した場合もその値を保持しなければならない（SHALL）。

#### Scenario: 失敗時のバージョン行

- **WHEN** バージョン値が得られた後に後続の段階が失敗する
- **THEN** 確定した Runtime セクションに取得済みのバージョン行が残る

### Requirement: ダウンロード表示セクションの追加

システムは `Runtime` セクションの後に、`COMMAND` / `LOG` / `RESULT` の順で ASCII 追記行を出力しなければならない（SHALL）。`LOG` は yt-dlp の行を解析せず到着順にすべて出力し、`LOG  | output` のタグ付き行として字下げしなければならない（SHALL）。`RESULT` は `RES` 行で status と finished 時刻を表示しなければならない（SHALL）。再描画、端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は禁止し（SHALL NOT）、bootstrap の段階行・`Runtime` 行は変更しない（SHALL NOT）。yt-dlp の出力行は UTF-8 のまま変更してはならない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** `--- [ RUNTIME ] ---` の後に `--- [ COMMAND ] ---` とコマンド行、`--- [ LOG ] ---`、最後に `--- [ RESULT ] ---` が出力される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** `LOG  | ` prefix 付きで1行追加され、既存の行は上書きされない

#### Scenario: 長い行の折り返し

- **WHEN** yt-dlp の行が長い
- **THEN** 折り返さず1行として出力され、`…` による切り詰めは行われない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap の段階行・Runtime 行は再出力されない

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
- **THEN** `LOG  | ` prefix 付きで到着順に出力され、最後に ASCII の最終ラベルが残る

### Requirement: yt-dlp 出力の保持

yt-dlp から届く行は、ANSI エスケープと bare CR を落とす以外は変更せず、UTF-8 のまま追記しなければならない（SHALL）。非 ASCII 文字を `?` などへ置換してはならない（SHALL NOT）。

#### Scenario: 日本語を含む出力

- **WHEN** yt-dlp が日本語のファイル名を含む行を出力する
- **THEN** その行は UTF-8 のまま出力され、文字化けせずに表示される

#### Scenario: 制御文字の除去

- **WHEN** yt-dlp の行に ANSI エスケープや bare CR が含まれる
- **THEN** それらだけが除去され、それ以外の文字は保持される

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

### Requirement: ダッシュボードのバナーとフッター

引数を付けて起動した場合、システムは 80 文字の `=` で上下を囲むバナーを表示しなければならない（SHALL）。バナーにはブランド名、バージョン、`mode: cli`、起動時刻を含めなければならない（SHALL）。処理の最後には同じ 80 文字の `=` でフッターを表示しなければならない（SHALL）。

#### Scenario: バナー

- **WHEN** 引数を付けて CLI を起動する
- **THEN** 80 文字の `=` 行、ブランド名・バージョン・モード・起動時刻を含む行、80 文字の `=` 行が順に出力される

#### Scenario: フッター

- **WHEN** 処理が完了する
- **THEN** 80 文字の `=` 行が最終行として出力される
