# video-download Specification

## Purpose

URL と yt-dlp 引数から動画ダウンロードを実行し、bootstrap が配置したツールだけを使って結果を通常の行として利用者へ届ける能力を提供する。

## Requirements

### Requirement: ダウンロード引数の入力

システムは `<URL> [-- <yt-dlp argv...>]` を argv として受け付けなければならない（SHALL）。URL は最初の引数とし、`--` より後の引数は yt-dlp へそのまま転送しなければならない（SHALL）。シェル文字列として解釈してはならず（SHALL NOT）、`--` より前の位置に URL がない場合はエラーを報告しなければならない（SHALL）。

#### Scenario: URL と yt-dlp 引数の分離

- **WHEN** `<URL> -- --no-playlist -o out.mp4` で起動する
- **THEN** URL と2つの yt-dlp 引数が区切られて得られる

#### Scenario: URL のみの起動

- **WHEN** `<URL>` だけで起動する
- **THEN** yt-dlp へ渡す引数は空となる

#### Scenario: URL の欠落

- **WHEN** `--` のみ、または空文字を URL として起動する
- **THEN** エラーが報告され非ゼロで終了する

### Requirement: 配置済みツールの直接起動

システムは bootstrap が配置した yt-dlp 実行ファイルをシェルを介さずに直接起動し、ユーザーから渡された引数を改変せずに渡さなければならない（SHALL）。子プロセスから配置済み ffmpeg と ffprobe を利用できる状態にしなければならない（SHALL）。

#### Scenario: yt-dlp の起動

- **WHEN** URL と yt-dlp 引数が与えられる
- **THEN** 配置済み yt-dlp が引数配列で起動され、PATH 上の別バイナリは使用されない

#### Scenario: ffmpeg の利用可能性

- **WHEN** yt-dlp が動画の変換に ffmpeg を必要とする
- **THEN** 配置済み ffmpeg と ffprobe のディレクトリが子プロセスの PATH に含まれる

#### Scenario: yt-dlp の失敗

- **WHEN** yt-dlp が非ゼロで終了する
- **THEN** 失敗が報告され、後続の処理は実行されない

### Requirement: ダウンロード出力の行表示

システムは bootstrap の最終表示が確定した後に、yt-dlp の stdout と stderr を通常の行として出力しなければならない（SHALL）。TTY の有無にかかわらず ANSI エスケープと bare CR を含めてはならず（SHALL NOT）、最後の出力を改行で終わらせなければならない（SHALL）。

#### Scenario: TTY での出力

- **WHEN** 端末でダウンロードを実行する
- **THEN** yt-dlp の行がパネルと混在せずに出力される

#### Scenario: 非 TTY での出力

- **WHEN** 標準出力をリダイレクトしてダウンロードを実行する
- **THEN** ANSI と bare CR のない通常の行だけが出力される

#### Scenario: シェルプロンプトの保持

- **WHEN** ダウンロードが完了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトが上書きされず、最終行は改行で終わる

### Requirement: ダウンロード失敗の報告

システムは準備または実行の段階で失敗した場合、失敗した段階と理由を報告し、非ゼロで終了しなければならない（SHALL）。失敗より後の段階は実行してはならない（SHALL NOT）。

#### Scenario: 準備段階の失敗

- **WHEN** URL の解釈または yt-dlp の配置確認に失敗する
- **THEN** 準備段階が失敗として報告され、実行段階は未実行のまま終了する

#### Scenario: 実行段階の失敗

- **WHEN** yt-dlp がエラーを返す
- **THEN** 実行段階の失敗理由が表示され、終了コードが非ゼロとなる
