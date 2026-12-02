# Tasks

## 1. レイアウトの responsive 化

- [x] 1.1 Options.svelte のメインコンテナを responsive に変更する (npm run build)
- [x] 1.2 コマンド textarea を `flex-1 min-h-[4rem]` に変更する (npm run build)
- [x] 1.3 ポップアップを `w-full max-w-[min(90vw,800px)] h-[min(80vh,600px)]` に変更する (npm run build)
- [x] 1.4 フォントサイズ・パディングを `sm:` / `md:` で段階的に調整する (npm run build)

## 2. Run.svelte の responsive 化

- [x] 2.1 Run.svelte のレイアウトを responsive にする (npm run build)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 ブラウザで複数のウィンドウサイズで表示が崩れないことを確認する (手動: browse で確認)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.