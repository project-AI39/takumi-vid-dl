# Spec Delta

## MODIFIED Requirements

### Requirement: ダウンロード出力の行表示

システムは bootstrap の表示の後に、yt-dlp Command / yt-dlp Output / Download Status をこの順で ASCII 追記行として表示しなければならない（SHALL）。TTY の有無にかかわらず同じ行を出力し、再描画、折り返し、打ち切り、色、スピナー、全画面描画、alternate screen、`Terminal::clear()` は使ってはならない（SHALL NOT）。yt-dlp の行は解析・切り捨てず到着順にすべて出力し、ANSI と bare CR だけを除去しなければならない（SHALL）。最後を改行で終らせなければならない（SHALL）。認証情報のマスクと終了コード判定は従来どおりとする（SHALL）。

#### Scenario: TTY での出力

- **WHEN** 端末でダウンロードを実行する
- **THEN** yt-dlp Command / yt-dlp Output / Download Status が bootstrap の後ろにこの順で追記行として表示される

#### Scenario: 非 TTY での出力

- **WHEN** 標準出力をリダイレクトしてダウンロードを実行する
- **THEN** TTY と同じ順序で全行が出力され、ANSI と bare CR は含まれない

#### Scenario: シェルプロンプトの保持

- **WHEN** ダウンロードが完了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトが上書きされず、最後の行は改行で終わる

#### Scenario: 実行コマンドの全文表示

- **WHEN** ランタイム既定値が入る引数で起動する
- **THEN** yt-dlp の実行ファイルと全引数が折り返さず1行で表示され、順序と内容は実行時と同じである

#### Scenario: 認証情報のマスク

- **WHEN** `--password SECRET` を渡す
- **THEN** yt-dlp Command には `PRIVATE` が表示され、yt-dlp へ渡される argv は `SECRET` のままである

#### Scenario: 短期オプションの = 付きマスク

- **WHEN** `-u=EQUSER` と `-p=EQPASS` を渡す
- **THEN** yt-dlp Command には `-u=PRIVATE` と `-p=PRIVATE` が表示され、yt-dlp へ渡される argv は元の値のままである

#### Scenario: 書き足しによる全ログ表示

- **WHEN** yt-dlp の出力が継続する
- **THEN** 到着したすべての行が既存行を上書きせずに追記され、古い行は捨てられない

#### Scenario: 長い行の折り返し表示

- **WHEN** yt-dlp の行が80文字を超える
- **THEN** その行は折り返されず、`…` で切り詰められずに1行として出力される

#### Scenario: 問題ありの表示

- **WHEN** stderr に WARNING が出たが yt-dlp が exit 0 で終わる
- **THEN** stderr 行が LOG に追記され、Download Status に色を使わず `WARN` が表示され、CLI は終了コード 0 で終了する

#### Scenario: エラーの表示

- **WHEN** yt-dlp が非ゼロで終了する
- **THEN** Download Status に色を使わず `ERROR` と exit code が表示され、CLI は非ゼロで終了する

#### Scenario: 警告とエラーの蓄積

- **WHEN** yt-dlp Output 中に複数の stderr 行が届く
- **THEN** すべての行が古い順に LOG へ出力され、最後の行に常に最終ラベルが残る
