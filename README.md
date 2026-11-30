# takumi-vid-dl

起動時にポータブルな Node.js / FFmpeg / yt-dlp を検証・配置し、配置済みの yt-dlp で動画をダウンロードする CLI です。

## 使い方

### 引数なし（bootstrap / フル画面 UI）

```text
takumi-vid-dl
```

runtime と yt-dlp を取得・検証して `<exe-dir>/.takumi-vid-dl/runtime/` へ配置し、4つのツールのバージョンを確認します。2回目以降は1日ごとに更新を確認します。

標準出力と標準入力が両方とも TTY の場合は、bootstrap をロゴ画面の裏で実行しながらフル画面 UI を起動します。bootstrap 完了後は結果画面へ移り、`LOGO` → `RESULT` → `OPTIONS` → `OUTPUT DIRECTORY` → `URLs` → `RUN` の6画面を順に表示します。Enter で次へ、Esc で前へ、q で終了します。各画面の操作ヒントはマウスでもクリックできます。設定の入力と yt-dlp の実行はまだ行いません。

パイプやリダイレクトなど TTY でない場合は、従来どおり行出力だけで bootstrap を実行します。引数を付けた場合は常に下記の pass-through 実行を行い、フル画面 UI は起動しません。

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

### ダウンロード時の表示

引数を付けた起動では、TTY の有無にかかわらず ASCII の追記行だけを出力します。ANSI 色、罫線、特殊グリフ、スピナー、カーソル移動は使いません。

```text
================================================================================
  TAKUMI VID DL  v0.1.0   |   mode: cli   |   started: 2026-12-01 01:52:00
================================================================================

+--- [ PREFLIGHT ] -------------------------------------------------------------
  CHK  | os             : detecting host platform ....................    [ OK ]
  CHK  | version        : checking tool & runtime versions ...........    [ OK ]

+--- [ RUNTIME ] ---------------------------------------------------------------
  ENV  | platform       : windows-x64
  ENV  | runtime dir    : ...
  ENV  | yt-dlp dir     : ...
  ENV  | Node.js        : v26.13.1
  ENV  | FFmpeg         : ffmpeg version ...
  ENV  | ffprobe        : ffprobe version ...
  ENV  | yt-dlp         : 2026.11.24.232653

+--- [ COMMAND ] ---------------------------------------------------------------
  CMD  | exec          : yt-dlp ... (実際のコマンド)

+--- [ LOG ] -------------------------------------------------------------------
  LOG  | yt-dlp の出力は UTF-8 のまま追記

+--- [ RESULT ] ----------------------------------------------------------------
  RES  | status        : OK     finished: 2026-12-01 01:52:01
  RES  | download      : OK
================================================================================
```

| 出力 | 内容 |
|---|---|
| 段階行 | 完了は `[OK] <段階名>`、失敗は `[ERROR] <段階名>: <理由>` |
| Runtime 行 | platform / runtime directory / Node.js / FFmpeg / ffprobe / yt-dlp の値をラベル付きで出力 |
| 最終行 | `READY` または `FAILED` と完了段階数・スキップ数・経過時間 |
| yt-dlp Command | 実際に起動する yt-dlp の実行ファイルと全引数。折り返さず1行で出力 |
| yt-dlp Output | yt-dlp の行を解析せず、到着順にすべて出力。切り捨てなし |
| Download status | `OK` / `WARN (stderr N lines)` / `ERROR (exit code N)` / `ERROR (no exit code)` |

yt-dlp の出力行は UTF-8 のまま変更せずに出力します。ANSI エスケープと bare CR だけを除去するため、日本語のファイル名もそのまま表示されます。

`yt-dlp Command` では `-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` と、それらの `=` 付き・短縮連結形（`-u=VALUE` / `-pVALUE` など）の値だけを `PRIVATE` に置き換えます。実際に yt-dlp へ渡す引数は変更されません。シェルに入力した時点のエコーは隠せないので、秘密はコマンドライン引数に書かないでください。`--headers` / `--add-headers` は yt-dlp に合わせて全文表示されます。

yt-dlp が `WARNING` だけを出して exit 0 の場合、CLI の終了コードは 0 のままです。`Download status` には `WARN` と表示されます。yt-dlp が非ゼロで終了した場合だけ、CLI も非ゼロで終了します。

## 配置先

| 用途 | パス |
|---|---|
| 実行ファイル | `<exe-dir>/.takumi-vid-dl/runtime/` |
| state | `<exe-dir>/.takumi-vid-dl/bootstrap-state.json` |
| 一時ファイル | `<exe-dir>/.takumi-vid-dl/tmp/<run-id>/`（終了時に削除） |

## 終了コード

- `0`: bootstrap 成功、または yt-dlp が `WARNING` のみで成功
- 非ゼロ: bootstrap 失敗、または yt-dlp が非ゼロで終了。`Download status` に理由が表示されます

## 開発

```text
cargo fmt --check
cargo build
cargo test
openspec validate --all --strict
```
