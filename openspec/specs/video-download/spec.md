# video-download Specification

## Purpose

URL と yt-dlp 引数から動画ダウンロードを実行し、bootstrap が配置したツールだけを使って結果を通常の行として利用者へ届ける能力を提供する。

## Requirements

### Requirement: ダウンロード引数の入力

システムは yt-dlp と同一の argv を引数として受け付け、ユーザーから渡された argv を解釈・並べ替え・文字列化せずに yt-dlp へ渡さなければならない（SHALL）。ランタイム既定値はユーザー argv の前方へ追加するだけで、ユーザー引数の順序や内容は変更しない（SHALL NOT）。URL の先頭固定と `--` による区切りは要求してはならない（SHALL NOT）。引数が空の場合はダウンロードを実行せず bootstrap のみを行わなければならない（SHALL）。OS が渡した引数の文字エンコーディングは不正な値でも保持し、シェル文字列へ組み直してはならない（SHALL NOT）。

#### Scenario: URL と yt-dlp 引数の分離

- **WHEN** `--no-playlist -o out.mp4 <URL>` で起動する
- **THEN** 3つの引数が順序・内容を変えずに yt-dlp へ渡される

#### Scenario: URL のみの起動

- **WHEN** `<URL>` だけで起動する
- **THEN** その1引数がそのまま yt-dlp へ渡される

#### Scenario: URL の欠落

- **WHEN** `--version` のように URL を含まない引数で起動する
- **THEN** エラーにはならず、その引数が yt-dlp へそのまま渡される

#### Scenario: 引数なしの起動

- **WHEN** 引数なしで起動する
- **THEN** bootstrap のみが実行され、yt-dlp は起動されない

#### Scenario: 旧形式の区切りは特別扱いしない

- **WHEN** `<URL> -- --no-playlist` で起動する
- **THEN** `--` は yt-dlp へそのまま渡され、`--no-playlist` は URL として扱われる

#### Scenario: 不正な文字エンコーディングを含む引数

- **WHEN** UTF-8 として不正なバイト列を含む引数で起動する
- **THEN** panic せず、そのバイト列が yt-dlp へそのまま渡される

### Requirement: JS ランタイム既定値の注入

ユーザーの argv に JavaScript ランタイムの指定が無い場合、システムは bootstrap が配置した Node.js を yt-dlp が利用できるようにする引数をユーザー argv の前方へ追加しなければならない（SHALL）。ユーザー argv に指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。指定の検出は最初の `--` までに限り、設定ファイル内の指定は走査してはならない（SHALL NOT）。

#### Scenario: 指定が無い場合

- **WHEN** `--no-playlist <URL>` で起動する
- **THEN** yt-dlp の argv は `--js-runtimes node:<配置先> --no-playlist <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--js-runtimes bun <URL>` で起動する
- **THEN** Node.js の既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: クリア指定がある場合

- **WHEN** `--no-js-runtimes <URL>` で起動する
- **THEN** Node.js の既定値は追加されず、yt-dlp の JavaScript ランタイムが無効化される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --js-runtimes` で起動する
- **THEN** `--` 以降は URL として扱われ、Node.js の既定値が追加される

### Requirement: ffmpeg / ffprobe の既定場所の注入

ユーザーの argv に `--ffmpeg-location` が無い場合、システムは bootstrap が配置した ffmpeg と ffprobe のディレクトリを指す `--ffmpeg-location <配置先>` をユーザー argv の前方へ追加しなければならない（SHALL）。指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。ffmpeg と ffprobe は同一ディレクトリに配置され、yt-dlp はこの1つの指定で両方を解決する。検出は最初の `--` までに限り、設定ファイルは走査してはならない（SHALL NOT）。

#### Scenario: 指定が無い場合

- **WHEN** `-o out.mp4 <URL>` で起動する
- **THEN** yt-dlp の argv は `--ffmpeg-location <配置先> -o out.mp4 <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--ffmpeg-location <PATH> <URL>` で起動する
- **THEN** 配置済みディレクトリの既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: 同値形式の指定がある場合

- **WHEN** `--ffmpeg-location=<PATH> <URL>` で起動する
- **THEN** 既定値は追加されず、`--ffmpeg-location=<PATH>` がそのまま渡される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --ffmpeg-location` で起動する
- **THEN** `--` 以降は URL として扱われ、配置済みディレクトリの既定値が追加される

### Requirement: UTF-8 出力の既定化

ユーザーの argv に `--encoding` が無い場合、システムは yt-dlp の出力を UTF-8 に固定する引数をユーザー argv の前方へ追加しなければならない（SHALL）。指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。検出は最初の `--` までに限り、設定ファイル内の指定は走査してはならない（SHALL NOT）。出力側のデコード方式は変更せず、yt-dlp が UTF-8 を出力することで文字化けを防がなければならない（SHALL）。

#### Scenario: 指定が無い場合

- **WHEN** `-o out.mp4 <URL>` で起動する
- **THEN** yt-dlp の argv は `--encoding utf-8 -o out.mp4 <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--encoding cp932 <URL>` で起動する
- **THEN** UTF-8 の既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: 同値形式の指定がある場合

- **WHEN** `--encoding=cp932 <URL>` で起動する
- **THEN** UTF-8 の既定値は追加されず、`--encoding=cp932` がそのまま渡される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --encoding` で起動する
- **THEN** `--` 以降は URL として扱われ、UTF-8 の既定値が追加される

#### Scenario: 日本語を含む出力

- **WHEN** cp932 ロケールの環境で日本語を含むファイル名をダウンロードする
- **THEN** 表示されるファイル名が文字化けせず、ディスク上のファイル名と一致する

### Requirement: 配置済みツールの直接起動

システムは bootstrap が配置した yt-dlp 実行ファイルをシェルを介さずに直接起動し、ユーザーから渡された引数を改変せずに渡さなければならない（SHALL）。子プロセスから配置済み ffmpeg と ffprobe を利用できる状態にしなければならない（SHALL）。

#### Scenario: yt-dlp の起動

- **WHEN** yt-dlp の argv が与えられる
- **THEN** 配置済み yt-dlp が引数配列で起動され、PATH 上の別バイナリは使用されない

#### Scenario: ffmpeg の利用可能性

- **WHEN** yt-dlp が動画の変換に ffmpeg を必要とする
- **THEN** 配置済み ffmpeg と ffprobe のディレクトリが子プロセスの PATH に含まれ、`--ffmpeg-location` でそのディレクトリが指定される

#### Scenario: yt-dlp の失敗

- **WHEN** yt-dlp が非ゼロで終了する
- **THEN** 失敗が報告され、後続の処理は実行されない

### Requirement: 不正な区切り文字の扱い

システムは引数の区切りに全角スペースなどの非 ASCII 空白を正規化してはならない（SHALL NOT）。そのような文字は argv トークンの一部として yt-dlp へそのまま渡し、yt-dlp が報告するエラーを利用者へ届けなければならない（SHALL）。半角スペースやタブの複数はシェルが分解した後の argv をそのまま使用する。

#### Scenario: 全角スペースで区切った引数

- **WHEN** `--encoding　utf-8` のように全角スペースで区切る
- **THEN** CLI は正規化せずにそのトークンを yt-dlp へ渡し、yt-dlp のエラーが表示される

#### Scenario: 半角スペースを複数置いた引数

- **WHEN** `--encoding    utf-8` のように半角スペースを複数置く
- **THEN** シェルが分解した同じ argv が使われ、通常どおり処理される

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

### Requirement: ダウンロード失敗の報告

システムは準備または実行の段階で失敗した場合、失敗した段階と理由を報告し、非ゼロで終了しなければならない（SHALL）。失敗より後の段階は実行してはならない（SHALL NOT）。

#### Scenario: 準備段階の失敗

- **WHEN** yt-dlp の配置確認または argv の構築に失敗する
- **THEN** 準備段階が失敗として報告され、実行段階は未実行のまま終了する

#### Scenario: 実行段階の失敗

- **WHEN** yt-dlp がエラーを返す
- **THEN** 実行段階の失敗理由が表示され、終了コードが非ゼロとなる
