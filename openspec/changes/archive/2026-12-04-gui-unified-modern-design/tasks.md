# Tasks

## 1. app.css テーマ統一

- [x] 1.1 Vite テンプレート残骸 CSS を完全削除。`--primary` をインディゴに統一。`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. Bootstrap.svelte のフラット化

- [x] 2.1 グラスモーフィズム/グラデーションを削除し、フラットな Card デザインに。ヘッダー/フッター/コンテンツのレイアウト統一。`npm --prefix frontend run build` が exit 0 であることを確認する

## 3. Options.svelte の shadcn 統一

- [x] 3.1 slate ベース → bg-background。ボタンを shadcn Button に。textarea を Card 内に。ヘッダー/フッター統一。`npm --prefix frontend run build` が exit 0 であることを確認する

## 4. Run.svelte の shadcn 統一

- [x] 4.1 slate ベース → bg-background。入力欄を shadcn Input/Textarea に。ヘッダー/フッター統一。`npm --prefix frontend run build` が exit 0 であることを確認する

## 5. Execution.svelte の shadcn 統一

- [x] 5.1 slate ベース → bg-background。ログエリアを Card 内に。ヘッダー/フッター統一。`npm --prefix frontend run build` が exit 0 であることを確認する

## 6. App.svelte のレイアウト統一

- [x] 6.1 全画面で統一されたヘッダー/フッターレイアウト。`npm --prefix frontend run build` が exit 0 であることを確認する

## 7. 検証

- [x] 7.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 7.2 `npm run tauri:dev` の smoke が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-unified-modern-design\tasks.md
