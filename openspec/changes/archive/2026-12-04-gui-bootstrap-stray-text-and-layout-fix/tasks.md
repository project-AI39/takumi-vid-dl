# Tasks

## 1. stray text 削除

- [x] 1.1 Bootstrap.svelte の末尾の stray text（`" path">` と `D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte`）を削除。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. 検証

- [x] 2.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 2.2 `npm run tauri:dev` の smoke が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-stray-text-and-layout-fix\tasks.md