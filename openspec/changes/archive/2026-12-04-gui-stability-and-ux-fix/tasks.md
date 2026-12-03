# Tasks

## 1. App.svelte の bootstrap 状態管理

- [x] 1.1 `App.svelte` に `bootstrapDone` state を追加し、Bootstrap に prop として渡す。Options に `onrecheck` prop を追加。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. Bootstrap.svelte の SPA 化 + 演出削除

- [x] 2.1 `min-h-screen` → `h-screen overflow-hidden` に変更。コンパクトレイアウト（gap/padding 縮小）。confetti/fade-in/staggered animation を削除。`npm --prefix frontend run build` が exit 0 であることを確認する

## 3. Options.svelte の戻るボタン削除 + 再チェックボタン

- [x] 3.1 戻るボタンを削除し、"再チェック" ボタンを追加。`onrecheck` prop を追加。`npm --prefix frontend run build` が exit 0 であることを確認する

## 4. Execution.svelte のボタン変更

- [x] 4.1 "最初に戻る" を「コマンド画面に戻る」に変更。`onBack` を呼んで screen='run' に遷移。`npm --prefix frontend run svelte-check --tsconfig ./tsconfig.app.json` が警告 0 であることを確認する

## 5. 検証

- [x] 5.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 5.2 `npm run tauri:dev` の smoke が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-stability-and-ux-fix\tasks.md