# Proposal

## Why

Options ページの → ボタンが `bootstrapDone` まで disabled になっているため、ブラウザや bootstrap 未完了時に次の画面 (Run) へ遷移できない。ページ送りが機能しない。

## What Changes

- Options.svelte の → ボタンを常に有効にし、bootstrap 未完了時は確認ダイアログを表示する。
- または、bootstrap 完了を待たずに遷移できるようにする (bootstrap はバックグラウンドで続行)。
- App.svelte の画面遷移ロジックを修正し、Options → Run が確実に動作するようにする。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI fix, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Options.svelte`, `frontend/src/App.svelte`。
- Dependencies: 既存。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。