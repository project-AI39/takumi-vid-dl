# Proposal

## Why

release ビルド（`windows_subsystem = "windows"` 有効）で exe を起動すると、bootstrap 中に node / ffmpeg / yt-dlp / yt-dlp --help を subprocess で起動する際に `CREATE_NO_WINDOW` フラグが設定されていないため、黒い console ウィンドウが大量に起動しては消える。GUI アプリとしての体験を損なう。

## What Changes

- `infra/process.rs` の `run_version` と `run_ytdlp` で subprocess 起動時に `CREATE_NO_WINDOW` (0x08000000) を設定
- `core/help.rs` の `fetch_help` で同様に設定
- Windows 限定の `#[cfg(windows)]` ガードで適用

## Capabilities

### New Capabilities

なし

### Modified Capabilities

なし（実装詳細の修正であり、spec レベルの behavior は変更しない）

## Impact

- `backend/src/infra/process.rs`（subprocess 起動フラグ追加）
- `backend/src/core/help.rs`（同上）
- Rust / CLI / GUI の behavior は変更なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\hide-subprocess-console-windows\proposal.md