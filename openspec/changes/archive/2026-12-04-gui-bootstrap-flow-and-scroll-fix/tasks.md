# Tasks

## 1. App.svelte の自動遷移停止

- [x] 1.1 `bootstrap-done` イベントリスナーを削除し、`screen = 'options'` を Bootstrap の "次へ" ボタンから呼ぶように変更。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. Bootstrap.svelte の修正

- [x] 2.1 `h-screen overflow-hidden` + コンパクトレイアウト。confetti/fade-in/staggered animation 削除。"次へ" ボタン追加。`npm --prefix frontend run build` が exit 0 であることを確認する

## 3. Options.svelte の戻る/再チェックボタン削除

- [x] 3.1 戻るボタンと再チェックボタンを削除。`onback`/`onrecheck` prop を削除。`npm --prefix frontend run build` が exit 0 であることを確認する

## 4. Execution.svelte のボタン変更

- [x] 4.1 "最初に戻る" → "コマンド画面に戻る" に変更。`onBack` を呼んで screen='options' に遷移。`npm --prefix frontend run svelte-check --tsconfig ./tsconfig.app.json` が警告 0 であることを確認する

## 5. 検証

- [x] 5.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 5.2 `npm run tauri:dev` の smoke が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-flow-and-scroll-fix\tasks.md