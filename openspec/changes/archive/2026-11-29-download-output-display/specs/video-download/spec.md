# Spec Delta

## ADDED Requirements

### Requirement: 不正な区切り文字の扱い

システムは引数の区切りに全角スペースなどの非 ASCII 空白を正規化してはならない（SHALL NOT）。そのような文字は argv トークンの一部として yt-dlp へそのまま渡し、yt-dlp が報告するエラーを利用者へ届けなければならない（SHALL）。半角スペースやタブの複数はシェルが分解した後の argv をそのまま使用する。

#### Scenario: 全角スペースで区切った引数

- **WHEN** `--encoding　utf-8` のように全角スペースで区切る
- **THEN** CLI は正規化せずにそのトークンを yt-dlp へ渡し、yt-dlp のエラーが表示される

#### Scenario: 半角スペースを複数置いた引数

- **WHEN** `--encoding    utf-8` のように半角スペースを複数置く
- **THEN** シェルが分解した同じ argv が使われ、通常どおり処理される

## MODIFIED Requirements

### Requirement: ダウンロード出力の行表示

システムは bootstrap の最終表示の後に、Command / Download / Result をこの順で出力しなければならない（SHALL）。Command は実行ファイルと全引数を折り返して全文表示し、表示用クローンの認証情報だけを PRIVATE に置き換える（SHALL）。実行用 argv は変更してはならない（SHALL NOT）。Download は yt-dlp の行を解析・保持せずに届き次第追加し、ANSI と bare CR を含めずに最後を改行で終わらせなければならない（SHALL NOT / SHALL）。Result は正常 / 問題あり / エラーのいずれかを表示し、WARNING のみで exit 0 の場合は終了コード 0 を維持しなければならない（SHALL）。

#### Scenario: TTY での出力

- **WHEN** 端末でダウンロードを実行する
- **THEN** Command / Download / Result が Summary の後ろにこの順で表示され、yt-dlp の行は bootstrap パネルと混在しない

#### Scenario: 非 TTY での出力

- **WHEN** 標準出力をリダイレクトしてダウンロードを実行する
- **THEN** 通常行として Command / Download / Result が出力され、ANSI と bare CR は含まれない

#### Scenario: シェルプロンプトの保持

- **WHEN** ダウンロードが完了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトが上書きされず、最後の行は改行で終わる

#### Scenario: 実行コマンドの全文表示

- **WHEN** ランタイム既定値が入る引数で起動する
- **THEN** yt-dlp の実行ファイルと全引数が折り返されて全文表示され、順序と内容は実行時と同じである

#### Scenario: 認証情報のマスク

- **WHEN** `--password SECRET` を渡す
- **THEN** Command には `PRIVATE` が表示され、yt-dlp へ渡される argv は `SECRET` のままである

#### Scenario: 短期オプションの = 付きマスク

- **WHEN** `-u=EQUSER` と `-p=EQPASS` を渡す
- **THEN** Command には `-u=PRIVATE` と `-p=PRIVATE` が表示され、yt-dlp へ渡される argv は元の値のままである

#### Scenario: 書き足しによる全ログ表示

- **WHEN** yt-dlp の出力が継続する
- **THEN** 各行が届き次第そのまま下へ追加され、全ログがメモリに保持されない

#### Scenario: 問題ありの表示

- **WHEN** stderr に WARNING または ERROR が出たが yt-dlp が exit 0 で終わる
- **THEN** Result に「問題あり」と stderr の行数が表示され、CLI は終了コード 0 で終了する

#### Scenario: エラーの表示

- **WHEN** yt-dlp が非ゼロで終了する
- **THEN** Result にエラーと exit code が表示され、CLI は非ゼロで終了する
