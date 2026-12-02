# Tasks

## 1. Execution.svelte 画面

- [x] 1.1 `frontend/src/Execution.svelte` を作成し、ログ表示エリア + 自動スクロールチェックボックス + 「最初に戻る」ボタンが表示されることを確認する (npm run build)
- [x] 1.2 Tauri event `log` を subscribe し、ログ行をリアルタイムで追記することを確認する (手動: browse で確認)
- [x] 1.3 自動スクロール (チェックボックス on) と手動スクロール (チェックボックス off) が動作することを確認する (手動: browse で確認)
- [x] 1.4 実行完了後に「最初に戻る」ボタンが表示されることを確認する (手動: browse で確認)

## 2. 画面遷移

- [x] 2.1 Run 画面の → (Run) ボタンで Execution 画面に遷移することを確認する (手動: browse で確認)
- [x] 2.2 Execution 画面の ← ボタンで Run 画面に戻ることを確認する (手動: browse で確認)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 `cargo tauri dev` で Execution 画面が表示され、ログがスクロールすることを確認する (手動)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.