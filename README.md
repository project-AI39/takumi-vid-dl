# takumi-vid-dl

Tauri 2 + Svelte 5 で構築された GUI と CLI を統合した動画ダウンローダーです。
起動時にポータブルな Node.js / FFmpeg / yt-dlp を検証・配置し、配置済みの yt-dlp で動画をダウンロードします。

- **GUI モード**: 引数なしで起動 → Tauri ウィンドウが開きます
- **CLI モード**: 引数を付けて起動 → ASCII 追記行で bootstrap + ダウンロード

## 使い方

### 引数なし（bootstrap）

```text
takumi-vid-dl
```

runtime と yt-dlp を取得・検証して `<exe-dir>/.takumi-vid-dl/runtime/` へ配置し、4つのツールのバージョンを確認します。2回目以降は1日ごとに更新を確認します。

引数の有無と TTY に関わらず、追記行 ASCII 表示で bootstrap とダウンロードを実行します。パイプやリダイレクトなど TTY でない場合も同じ表示になります。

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

ユーザーが対応する引数を指定しない場合、次の4つを引数の前方へ自動追加します。

| 配置済みツール | 追加される引数 |
|---|---|
| Node.js | `--js-runtimes node:<exe-dir>/.takumi-vid-dl/runtime/node` |
| ffmpeg / ffprobe | `--ffmpeg-location <exe-dir>/.takumi-vid-dl/runtime/ffmpeg` |
| 出力符号 | `--encoding utf-8` |
| 中間ファイル | `--paths temp:<exe-dir>/.takumi-vid-dl/tmp/task-<pid>` |

ffmpeg と ffprobe は同じディレクトリに配置されています。yt-dlp には ffprobe を個別に指定するオプションが無く、`--ffmpeg-location` 1つで両方を解決します。PATH にも配置済みディレクトリを追加しているため、ユーザー指定がない場合のフォールバックとして機能します。

`--encoding utf-8` は yt-dlp の出力を UTF-8 に固定します。OS のロケールやコンソールのコードページ、シェルの設定に依らず、日本語などのファイル名が文字化けせずに表示されます。`chcp` / `PYTHONIOENCODING` / PowerShell の `[Console]::OutputEncoding` を変更する必要はありません。

`--paths temp:` は中間ファイル（分割後の動画・音声など）の置き場所を固定します。プロセスごとに `tmp/task-<pid>` を使うため、アプリを同時に起動しても途中ファイルが衝突しません。ダウンロード開始前に中身を空にし、終了時に削除します。出力先の `--paths <folder>` / `--paths home:<folder>` と併用でき、ユーザーが `temp:` を明示した場合だけ既定を追加しません。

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

:: 中間ファイルの置き場所を変更する（temp: の既定値は入らない）
takumi-vid-dl --paths temp:C:\my-cache <URL>
```

検出はコマンドライン引数のみを対象とします。`yt-dlp.conf` などの設定ファイル内にある指定は走査しないため、自動追加を止めたい場合はコマンドライン側で指定してください。

### ダウンロード時の表示

引数を付けた起動では、TTY の有無にかかわらず ASCII の追記行だけを出力します。ANSI 色、罫線、特殊グリフ、スピナー、カーソル移動は使いません。

```text
================================================================================
  TAKUMI VID DL  v0.2.0   |   mode: cli   |   started: 2026-12-01 01:52:00
================================================================================

--- [ PREFLIGHT ] --------------------------------------------------------------
  CHK  | os             : detecting host platform                  [ OK ]
  CHK  | version        : checking tool & runtime versions         [ OK ]

--- [ RUNTIME ] ----------------------------------------------------------------
  ENV  | platform       : windows-x64
  ENV  | runtime dir    : ...
  ENV  | yt-dlp dir     : ...
  ENV  | Node.js        : v26.13.1
  ENV  | FFmpeg         : ffmpeg version ...
  ENV  | ffprobe        : ffprobe version ...
  ENV  | yt-dlp         : 2026.11.24.232653

--- [ COMMAND ] ----------------------------------------------------------------
  CMD  | exec          : yt-dlp ... (実際のコマンド)

--- [ LOG ] --------------------------------------------------------------------
  LOG  | yt-dlp の出力は UTF-8 のまま追記

--- [ RESULT ] -----------------------------------------------------------------
  RES  | status         : OK     finished: 2026-12-01 01:52:01
================================================================================
```

| 出力 | 内容 |
|---|---|
| 段階行 | 完了は `[ OK ]`、失敗は `[ ERROR ]`。失敗理由は次の行に表示 |
| Runtime 行 | platform / runtime dir / yt-dlp dir / Node.js / FFmpeg / ffprobe / yt-dlp の値をラベル付きで出力 |
| 最終行 | status (`OK` / `WARN` / `ERROR` / `FAILED`) と finished 時刻 |
| yt-dlp Command | 実際に起動する yt-dlp の実行ファイルと全引数。折り返さず1行で出力 |
| yt-dlp Output | yt-dlp の行を解析せず、到着順にすべて出力。切り捨てなし |

yt-dlp の出力行は UTF-8 のまま変更せずに出力します。ANSI エスケープと bare CR だけを除去するため、日本語のファイル名もそのまま表示されます。

`yt-dlp Command` では `-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` と、それらの `=` 付き・短縮連結形（`-u=VALUE` / `-pVALUE` など）の値だけを `PRIVATE` に置き換えます。実際に yt-dlp へ渡す引数は変更されません。シェルに入力した時点のエコーは隠せないので、秘密はコマンドライン引数に書かないでください。`--headers` / `--add-headers` は yt-dlp に合わせて全文表示されます。

yt-dlp が `WARNING` だけを出して exit 0 の場合、CLI の終了コードは 0 のままです。`Download status` には `WARN` と表示されます。yt-dlp が非ゼロで終了した場合だけ、CLI も非ゼロで終了します。

## 配置先

| 用途 | パス |
|---|---|
| 実行ファイル | `<exe-dir>/.takumi-vid-dl/runtime/` |
| state | `<exe-dir>/.takumi-vid-dl/bootstrap-state.json` |
| 一時ファイル | `<exe-dir>/.takumi-vid-dl/tmp/`（中間ファイルの既定先は `task-<pid>/`） |
| 起動中の一時領域 | `<exe-dir>/.takumi-vid-dl/tmp/run-<pid>/`（使用時に作成・終了時に削除） |
| 中間ファイル | `<exe-dir>/.takumi-vid-dl/tmp/task-<pid>/`（ダウンロード後に削除、残っていても次回起動時に削除） |

## 終了コード

- `0`: bootstrap 成功、または yt-dlp が `WARNING` のみで成功
- 非ゼロ: bootstrap 失敗、または yt-dlp が非ゼロで終了。`Download status` に理由が表示されます

## 開発

```text
cargo fmt --check
cargo build --workspace
cargo test --workspace
openspec validate --all --strict
```

単一バイナリ `takumi-vid-dl` (GUI/CLI 両モード) が `target/debug/` に出ます。
root `Cargo.toml` はビルド成果物を出さない virtual manifest です
(Rust: `backend/` 単一 package に Tauri バックエンドとコアを統合)。

frontend の型・a11y 検証:

```text
npm --prefix frontend run build
npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json
```


## GUI (Tauri)

引数なしで `takumi-vid-dl` を起動すると Tauri 2 + Svelte 5 の GUI が開きます。
引数を付けて起動すると CLI モード (ASCII 追記行) で動作します。

Tauri の hook (`beforeDevCommand`/`beforeBuildCommand`) は repo root から
実行される前提で `npm --prefix frontend ...` に統一しています。
`frontendDist` (`../frontend/dist`) のみ `backend/` 基準の相対パスです。

### ビルド

```text
cargo build --manifest-path backend/Cargo.toml
npm run tauri:build
npm run build
```

### 開発

```text
npm run dev
npm run tauri:dev
```


## ビルドモード

| モード | コマンド | 説明 |
|---|---|---|
| ライブコーディング | `npm run dev` | Vite HMR + Tauri dev (HMR) |
| デバッグビルド | `npm run build:debug` | cargo build + npm build (debug) |
| リリースビルド | `npm run build:release` | cargo tauri build (release) |

### 実行

```text
# GUI モード (引数なし)
./target/debug/takumi-vid-dl.exe

# CLI モード (引数あり)
./target/debug/takumi-vid-dl.exe --version
```
