# Tasks

## 1. App.svelte の state 保持

- [x] 1.1 `App.svelte` に `runUrls` と `runOutputFolder` の `$state` を追加し、`Run.svelte` に bind する。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. Options.svelte の戻るボタン修正

- [x] 2.1 `Options.svelte` に `onback` prop を追加し、戻るボタンの `window.history.back()` を `onback` 呼び出しに変更。`App.svelte` で `screen = 'bootstrap'` に設定。`npm --prefix frontend run build` が exit 0 であることを確認する

## 3. Execution.svelte の修正

- [x] 3.1 戻るボタンを削除し、`onBack` prop を削除。`App.svelte` から `onBack` を削除。`npm --prefix frontend run build` が exit 0 であることを確認する
- [x] 3.2 "最初に戻る" を `viewport.scrollTo({ top: 0, behavior: 'smooth' })` + `autoScroll = false` に修正。`npm --prefix frontend run svelte-check --tsconfig ./tsconfig.app.json` が警告 0 であることを確認する

## 4. Bootstrap.svelte の SPA 化

- [x] 4.1 `min-h-screen` → `h-screen overflow-hidden` に変更。runtime info を ScrollArea で内部スクロール。`npm --prefix frontend run build` が exit 0 であることを確認する

## 5. Run.svelte の名前変更

- [x] 5.1 "Run" → "実行設定" に変更。`npm --prefix frontend run build` が exit 0 であることを確認する

## 6. 検証

- [x] 6.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 6.2 `npm run tauri:dev` の smoke（全画面遷移 + state 保持 + 戻るボタン動作）が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-navigation-and-layout-fix\tasks.md