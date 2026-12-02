# Proposal

## Why

起動時の bootstrap (8 段階 + バージョン確認) の進捗を GUI で表示する画面が必要。CLI の ASCII 追記行と同じ情報を GUI で視覚的に表示する。

## What Changes

- `frontend/src/Bootstrap.svelte` (新規) を作成する。
  - 上部: 「匠 video downloader」ロゴ (スペースが余る場合のみ)
  - 中部: 8 段階の進捗 (段階名 + status マーカー + 理由)
  - 下部: Runtime 情報 (platform, runtime dir, Node.js, FFmpeg, ffprobe, yt-dlp)
  - 最終行: READY / FAILED
- Tauri event `progress` を subscribe し、ProgressState をリアルタイムで反映する。
- bootstrap 完了後に Options 画面へ自動遷移する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Bootstrap.svelte` (新規), `frontend/src/App.svelte` (画面遷移)。
- Dependencies: 既存 (Svelte 5, Tailwind 4)。新規依存なし。
- Unchanged: Rust コア (startup::run は既に progress event を emit)。