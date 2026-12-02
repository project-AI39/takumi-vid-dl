# Tasks

## 1. ナビゲーション修正

- [x] 1.1 Options.svelte の → ボタンを常に有効にし、bootstrap 未完了時は確認ダイアログを表示する (npm run build)
- [x] 1.2 bootstrapDone の初期値をブラウザでは true にする (npm run build)
- [x] 1.3 App.svelte の画面遷移が確実に動作することを確認する (手動: browse で確認)

## 2. 検証

- [x] 2.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 2.2 ブラウザで → ボタンを押して Run 画面に遷移することを確認する (手動: browse で確認)
- [x] 2.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.