# takumi-vid-dl

起動時にポータブルな Node.js / FFmpeg / yt-dlp を検証・配置し、配置済みの yt-dlp で動画をダウンロードする CLI です。

## 使い方

### 引数なし（bootstrap）

```text
takumi-vid-dl
```

runtime と yt-dlp を取得・検証して `<exe-dir>/.takumi-vid-dl/runtime/` へ配置し、4つのツールのバージョンを表示します。2回目以降は1日ごとに更新を確認します。

### ダウンロード

```text
takumi-vid-dl <yt-dlp の引数...>
```

引数は yt-dlp と同じ形式 `yt-dlp [OPTIONS] [--] URL [URL...]` で指定します。シェル文字列に組み直さず、そのまま yt-dlp へ渡します。

例:

```text
takumi-vid-dl --no-playlist -o "%(title)s.%(ext)s" https://www.youtube.com/watch?v=VIDEO_ID
```

URL は好きな位置に置けます。`--` を付けた場合、以降は yt-dlp の規則どおり URL として扱われます。URL が無い場合も自前ではエラーにせず、yt-dlp へそのまま渡します。

### ランタイムと出力の既定値

ユーザーが対応する引数を指定しない場合、次の3つを引数の前方へ自動追加します。

| 配置済みツール | 追加される引数 |
|---|---|
| Node.js | `--js-runtimes node:<exe-dir>/.takumi-vid-dl/runtime/node` |
| ffmpeg / ffprobe | `--ffmpeg-location <exe-dir>/.takumi-vid-dl/runtime/ffmpeg` |
| 出力符号 | `--encoding utf-8` |

ffmpeg と ffprobe は同じディレクトリに配置されています。yt-dlp には ffprobe を個別に指定するオプションが無く、`--ffmpeg-location` 1つで両方を解決します。PATH にも配置済みディレクトリを追加しているため、ユーザー指定がない場合のフォールバックとして機能します。

`--encoding utf-8` は yt-dlp の出力を UTF-8 に固定します。OS のロケールやコンソールのコードページ、シェルの設定に依らず、日本語などのファイル名が文字化けせずに表示されます。`chcp` / `PYTHONIOENCODING` / PowerShell の `[Console]::OutputEncoding` を変更する必要はありません。

上書きするには、普通に yt-dlp の引数を書いてください。

```text
:: ffmpeg / ffprobe を別の場所にする（単一値オプションは後勝ち）
takumi-vid-dl --ffmpeg-location C:\tools\ffmpeg <URL>

:: JavaScript ランタイムを bun にする
:: --js-runtimes は「追加」型で優先度が固定（deno > node > quickjs > bun）なので、
:: 先に --no-js-runtimes でクリアしてから指定する
takumi-vid-dl --no-js-runtimes --js-runtimes bun <URL>

:: 出力符号を明示的に変更する（UTF-8 の既定値は入らない）
:: 日本語 Windows では文字化けが戻るため、通常は指定しないでください
takumi-vid-dl --encoding cp932 <URL>
```

検出はコマンドライン引数のみを対象とします。`yt-dlp.conf` などの設定ファイル内にある指定は走査しないため、自動追加を止めたい場合はコマンドライン側で指定してください。

## 配置先

| 用途 | パス |
|---|---|
| 実行ファイル | `<exe-dir>/.takumi-vid-dl/runtime/` |
| state | `<exe-dir>/.takumi-vid-dl/bootstrap-state.json` |
| 一時ファイル | `<exe-dir>/.takumi-vid-dl/tmp/<run-id>/`（終了時に削除） |

## 終了コード

- `0`: bootstrap またはダウンロードが成功
- 非ゼロ: 失敗。理由が標準エラー出力に表示されます

## 開発

```text
cargo fmt --check
cargo build
cargo test
openspec validate --all --strict
```
