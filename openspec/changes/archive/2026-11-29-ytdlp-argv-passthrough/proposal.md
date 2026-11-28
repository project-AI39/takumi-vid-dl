# Proposal

前提: 全 change が archive 済みで、spec 5件 / 32 requirements、unit 94件を基準とする。`video-download` の現在の入力契約は `<URL> [-- <yt-dlp argv...>]` である。

## Why

yt-dlp の公式形式は `yt-dlp [OPTIONS] [--] URL [URL...]` だが、現行 CLI は URL を先頭に固定し `--` を区切りとして強制している。この差分が自前の入力解釈とテストを生み、`--version` や複数 URL、URL 後のオプションといった yt-dlp の機能をそのまま使えない。さらに bootstrap は Node.js と ffmpeg / ffprobe を配置しているのに yt-dlp へ明示指定しておらず、既定で deno のみが有効な JS ランタイムが使われず、ffmpeg 側も PATH 任せになっている。

## What Changes

- **BREAKING**: 入力契約を `<URL> [-- <yt-dlp argv...>]` から yt-dlp と同一の argv（`takumi-vid-dl <yt-dlp の argv...>`）へ変更する。URL の先頭固定と `--` 区切りは廃止する
- 引数を `std::env::args_os()` で取得し、`OsString` のまま yt-dlp のargvとして渡す。不正 UTF-8 や不正サロゲートで panic させない
- 引数が空の場合は従来どおり bootstrap のみを実行する。`cli-foundation` の契約は変更しない
- ユーザー argv に JS ランタイム指定が無い場合のみ、配置済み Node.js を使う `--js-runtimes node:<node_dir>` を前方へ追加する。指定がある場合はユーザー指定を優先する
- ユーザー argv に `--ffmpeg-location` が無い場合のみ、配置済み ffmpeg / ffprobe のディレクトリを指す `--ffmpeg-location <ffmpeg_dir>` を前方へ追加する。yt-dlp には `ffprobe` 個別指定オプションが無く、両方を1ディレクトリで解決するためである
- 旧形式は廃止し、README と spec の例を yt-dlp 形式へ更新する
- 出力側（ANSI 除去・非 UTF-8 バイトの保持）は今回の対象外とし、design.md に保留として記録する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `video-download`: 入力契約を yt-dlp と同一の argv へ変更し、JS ランタイムと ffmpeg / ffprobe の既定値、およびユーザー指定を優先する requirement を追加する

## Impact

- 変更: `src/cli.rs` / `src/cli/tests.rs` / `src/app.rs` / `src/video.rs` / `src/video/tests.rs` / `src/infra/process.rs` / `README.md`
- spec delta: `openspec/changes/ytdlp-argv-passthrough/specs/video-download/spec.md`
- 不変: bootstrap 8段階 / UI パネル / `cli-foundation` / ダウンロード行出力の形式
- 移行コスト: 既存の `<URL> -- <argv>` 形式は動作しなくなる。README の例を書き換える必要がある
- 注記: ffmpeg と ffprobe は yt-dlp 側に個別指定オプションが無く、`--ffmpeg-location` 1つで両方を指定する。PATH はフォールバックとして残す
- 出力側の堅実化は別 change として保留する（外部挙動変更を伴うため spec 判断が必要）
