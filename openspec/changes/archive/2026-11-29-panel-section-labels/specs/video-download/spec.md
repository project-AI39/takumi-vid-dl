# Spec Delta

## MODIFIED Requirements

### Requirement: ダウンロード出力の行表示

システムは bootstrap の最終表示の後に、yt-dlp Command / yt-dlp Output / Download Status をこの順で表示しなければならない（SHALL）。TTY では同じ Ratatui パネル内に yt-dlp Command の折り返し全文と最大10描画行の yt-dlp Output、警告／エラーを蓄積する Download Status を描画し、行の到着ごとに再描画する。非 TTY ではパネルを出さず yt-dlp Output の全行を出力する。yt-dlp 由来の ANSI と bare CR は除去し、最後を改行で終わらせる（SHALL NOT / SHALL）。認証情報のマスクと終了コード判定は従来どおりとする（SHALL）。

#### Scenario: TTY での出力

- **WHEN** 端末でダウンロードを実行する
- **THEN** yt-dlp Command / yt-dlp Output / Download Status が Status の後ろにこの順で表示され、yt-dlp の行は同じパネルに統合される

#### Scenario: 非 TTY での出力

- **WHEN** 標準出力をリダイレクトしてダウンロードを実行する
- **THEN** 通常行として yt-dlp Command / yt-dlp Output の全行 / Download Status が出力され、ANSI と bare CR は含まれない

#### Scenario: シェルプロンプトの保持

- **WHEN** ダウンロードが完了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトが上書きされず、最後の行は改行で終わる

#### Scenario: 実行コマンドの全文表示

- **WHEN** ランタイム既定値が入る引数で起動する
- **THEN** yt-dlp の実行ファイルと全引数が折り返されて全文表示され、順序と内容は実行時と同じである

#### Scenario: 認証情報のマスク

- **WHEN** `--password SECRET` を渡す
- **THEN** yt-dlp Command には `PRIVATE` が表示され、yt-dlp へ渡される argv は `SECRET` のままである

#### Scenario: 短期オプションの = 付きマスク

- **WHEN** `-u=EQUSER` と `-p=EQPASS` を渡す
- **THEN** yt-dlp Command には `-u=PRIVATE` と `-p=PRIVATE` が表示され、yt-dlp へ渡される argv は元の値のままである

#### Scenario: 書き足しによる全ログ表示

- **WHEN** yt-dlp の出力が継続する
- **THEN** TTY では折り返した描画行が増えるに応じてエリアが伸び、最大10行で打ち止めて古い描画行から捨てられ、非 TTY では元の全行が出力されて失われない

#### Scenario: 長い行の折り返し表示

- **WHEN** yt-dlp の行がパネルの本文幅を超える
- **THEN** その行は複数行に折り返されて全文表示され、`…` で切り詰められない

#### Scenario: 問題ありの表示

- **WHEN** stderr に WARNING または ERROR が出たが yt-dlp が exit 0 で終わる
- **THEN** Download Status に警告／エラー行が色付きで並び、最後に「問題あり（stderr N行）」が表示され、CLI は終了コード 0 で終了する

#### Scenario: エラーの表示

- **WHEN** yt-dlp が非ゼロで終了する
- **THEN** Download Status にエラー行が赤で並び、最後にエラーと exit code が表示され、CLI は非ゼロで終了する

#### Scenario: 警告とエラーの蓄積

- **WHEN** yt-dlp Output 中に複数の stderr 行が届く
- **THEN** Download Status に古い順で最大10描画行まで追加され、最後の行が常に最終ラベルになる
