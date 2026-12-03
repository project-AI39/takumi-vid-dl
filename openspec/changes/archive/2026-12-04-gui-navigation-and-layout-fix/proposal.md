# Proposal

## Why

GUI の SPA ナビゲーションに複数の不具合がある。Bootstrap 画面がスクロール可能で SPA として画面に収まっていない、Options の戻るボタンが `window.history.back()` で機能しない、Run 画面で戻ると urls/outputFolder がリセットされる、Execution 画面に不要な戻るボタンがある、"最初に戻る" が機能しない。

## What Changes

- Bootstrap 画面を `h-screen overflow-hidden` にして SPA 化（内部スクロールのみ）
- Options の戻るボタンを `onback` prop に変更し、App.svelte で screen='bootstrap' に遷移
- Run 画面の urls/outputFolder を App.svelte で state として保持し、リセット防止
- Execution 画面の戻るボタンを削除
- Execution の "最初に戻る" を `scrollTo({ top: 0 })` で修正
- "Run" 画面名を "実行設定" に変更

## Capabilities

### New Capabilities

なし

### Modified Capabilities

- `gui-wizard`: Execution 画面の戻るボタン削除、Run 画面の state 保持、Bootstrap の SPA 化

## Impact

- `frontend/src/App.svelte`（state 保持、navigation 修正）
- `frontend/src/Bootstrap.svelte`（SPA 化）
- `frontend/src/Options.svelte`（onback prop）
- `frontend/src/Run.svelte`（state persist、名前変更）
- `frontend/src/Execution.svelte`（戻るボタン削除、scrollTo 修正）
- `openspec/specs/gui-wizard/spec.md`（delta spec）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-navigation-and-layout-fix\proposal.md