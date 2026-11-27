# Proposal

## Why

旧 GUI はダウンロード作業の直前に依存準備を行っており、作業開始まで状態が分かりにくかった。新しい CLI では起動時に OS/ARCH を特定し、runtime と yt-dlp を `.takumi-vid-dl/` 配下へポータブルに用意したうえでバージョン確認までを一括で行い、その進行を簡潔に見せる必要がある。

## What Changes

- **BREAKING**: 引数なし起動の動作を `Hello, world!` 出力から bootstrap 処理へ置き換える。
- OS と CPU アーキテクチャを判定し、6プラットフォームの runtime asset と yt-dlp nightly asset を対応付ける。
- ネットワークアクセス前に、配置先・権限・asset 名・チェックサム情報・state ファイルなど必要な前提をすべて確認する。
- `runtime-v1.0.0` のプラットフォーム ZIP と SHA256SUMS / manifest を取得・検証し、Node.js / FFmpeg / ffprobe を個別に比較して更新が必要なコンポーネントだけを `.takumi-vid-dl/runtime/` へ展開する。
- `yt-dlp/yt-dlp-nightly-builds` の最新 release を取得する。更新確認は前回チェックから既定1日間隔を空け、Node.js / FFmpeg / ffprobe / yt-dlp ごとに state を保持する。最新確認または更新成功時のみ `last_updated_at` を進め、間隔内や失敗時は据え置く。
- Node.js、FFmpeg、ffprobe、yt-dlp のバージョンコマンドを実行し、長い出力は先頭行など必要な部分だけを画面に表示する。
- Ratatui でフルスクリーンにしない、進捗バーと状態行だけの小さな画面を表示する。ダウンロード中も画面が固まらないように更新し続ける。
- 検証失敗・取得失敗時は fail-fast し、不完全なファイルを配置しない。

## Capabilities

### New Capabilities

- `runtime-bootstrap`: 起動時にプラットフォームを判定し、必要な前提を揃えたうえで runtime と yt-dlp を検証済み・ポータブルな形で配置する。
- `runtime-version-reporting`: 配置した各ツールのバージョンを実行確認し、簡潔な形で利用者に提示する。
- `cli-progress-display`: 起動処理の状態と進捗を、フルスクリーンにならない小さな端末画面で継続的に表示する。

### Modified Capabilities

- `cli-foundation`: 引数なし起動時の標準出力と終了状態の契約を bootstrap 処理に合わせて変更する。

## Impact

- `Cargo.toml` に HTTP、JSON、日時、ZIP、ハッシュ、Ratatui / crossterm の依存を追加する。
- `src/main.rs` と新規モジュールに bootstrap、取得、検証、表示の処理を追加する。
- 配置先は `std::env::current_exe()` を基準とし、EXE と同じディレクトリには `.takumi-vid-dl/` だけを置く。その配下に `runtime/`（node / ffmpeg / yt-dlp / manifest）、state ファイル、ダウンロード用 tmp をまとめる。
- GitHub Releases の asset は既存の `runtime-v1.0.0` を読み取るだけで、公開・変更・削除は行わない。
- `archive/` の旧 Tauri / GUI コードは変更しない。Tauri 依存、`windows_subsystem = "windows"`、`current_dir()` 基準の配置は踏襲しない。
