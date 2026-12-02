# Proposal

## Why

現在の UI は固定サイズ前提で、ウィンドウサイズを変更するとレイアウトが崩れる。Tailwind の responsive utilities を活用し、あらゆるウィンドウサイズで美しく表示されるようにする。

## What Changes

- `frontend/src/Options.svelte` のレイアウトを responsive にする (flex/grid, min/max width, overflow handling)。
- ポップアップのサイズを `vh`/`vw` ベースに変更し、小さいウィンドウでも収まるようにする。
- フォントサイズ・パディングを responsive にする (sm/md/lg breakpoints)。
- ダークモード対応 (Tailwind 4 の dark: variant)。
- 全体的に shadcn-svelte のデザインシステム (Card, Dialog, ScrollArea) に統一する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI refinement, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Options.svelte`, `frontend/src/App.svelte`, `frontend/src/app.css`。
- Dependencies: 既存 (Tailwind 4, shadcn-svelte)。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。