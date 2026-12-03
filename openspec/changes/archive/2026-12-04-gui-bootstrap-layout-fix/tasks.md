# Tasks

## 1. Bootstrap レイアウト修正

- [x] 1.1 左カラムのカードを統合し、コンパクト化。gap/padding を縮小。`npm --prefix frontend run build` が exit 0 であることを確認する
- [x] 1.2 "次へ" ボタンを画面下部に固定配置。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. 検証

- [x] 2.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 2.2 `npm run tauri:dev` の smoke が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-layout-fix\tasks.md