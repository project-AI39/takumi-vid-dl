# Design

## Context

- Bootstrap.svelte の末尾に stray text `" path"> D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte` が残っている
- これは前回の write 操作でファイルパスがコンテンツに混入した
- また、画面が1ページに収まっていない

## Goals / Non-Goals

**Goals:**
- stray text を削除
- Bootstrap 画面が1ページに収まる

**Non-Goals:**
- バックエンド変更
- 画面数の増減

## Decisions

### D1: stray text 削除

Bootstrap.svelte の末尾の 2 行（`" path">` と `D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte`）を削除。

### D2: レイアウトコンパクト化

既存のコンパクトレイアウトを維持し、必要に応じてさらに縮小。

## Risks / Trade-offs

- [Risk] stray text が再発 → Mitigation: write 操作後の確認

## Migration Plan

1. stray text 削除
2. build + svelte-check 検証
3. tauri:dev smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-stray-text-and-layout-fix\design.md