# Proposal

## Why

yt-dlp の実行ログを GUI で表示する画面が必要。自動スクロール (常に最新行) と手動スクロール (自由閲覧) を切り替えられるようにする。実行完了後に「最初に戻る」ボタンを表示する。

## What Changes

- `frontend/src/Execution.svelte` (新規) を作成する。
  - スクロール可能なログ表示エリア。
  - 「常に最新行を表示」チェックボックス (チェック中は自動スクロール、手動スクロールでチェック解除)。
  - 実行完了後に「最初に戻る」ボタンを表示。
- Tauri event `log` を subscribe し、ログ行をリアルタイムで追記する。
- Run 画面の → ボタンで Execution 画面に遷移する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Execution.svelte` (新規), `frontend/src/Run.svelte` (遷移追加), `frontend/src/App.svelte` (画面遷移)。
- Dependencies: 既存。新規依存なし。
- Unchanged: Rust コア (run_ytdlp command は既に log event を emit)。