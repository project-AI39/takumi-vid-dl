# Proposal

## Why

ウィンドウサイズを変更すると左右に余白ができたりレイアウトが崩れる。Tailwind の responsive utilities と flex/grid を活用し、あらゆるウィンドウサイズで美しく表示されるようにする。

## What Changes

- `frontend/src/Options.svelte` と `frontend/src/Run.svelte` のレイアウトを responsive にする。
- 固定幅/高さを `min()` / `max()` / `%` / `vh` / `vw` に変更し、余白を排除する。
- コンテナを `flex-1` で伸縮させ、ウィンドウサイズに追従させる。
- ポップアップを `min(90vw, 800px)` × `min(80vh, 600px)` で制約する。
- フォントサイズ・パディングを responsive breakpoints (sm/md/lg) で調整する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI refinement, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Options.svelte`, `frontend/src/Run.svelte`, `frontend/src/App.svelte`。
- Dependencies: 既存 (Tailwind 4)。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。