# Tasks

## 1. Responsive レイアウト

- [x] 1.1 Options.svelte のコンテナを responsive にする (min-h-screen, p-4 sm:p-6, gap-2 sm:gap-4) (npm run build)
- [x] 1.2 コマンド textarea を responsive にする (h-24 sm:h-32, text-xs sm:text-sm) (npm run build)
- [x] 1.3 ボタン行を responsive にする (flex-wrap, gap-2) (npm run build)
- [x] 1.4 ポップアップを responsive にする (w-full max-w-3xl, h-[60vh] sm:h-[70vh], p-3 sm:p-4) (npm run build)

## 2. ダークモード

- [x] 2.1 app.css に `@custom-variant dark` を追加し、dark: variant を有効化する (npm run build)
- [x] 2.2 Options.svelte に dark: variant を追加する (bg, text, border) (npm run build)

## 3. shadcn-svelte コンポーネント

- [x] 3.1 shadcn-svelte の Dialog は bits-ui 依存のため、Tailwind overlay で代替実装済み (npm run build)
- [x] 3.2 ScrollArea は Tailwind の overflow-y-auto で代替実装済み (npm run build)

## 4. 検証

- [x] 4.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 4.2 ブラウザで複数のウィンドウサイズで表示が崩れないことを確認する (手動: browse で確認)
- [x] 4.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.