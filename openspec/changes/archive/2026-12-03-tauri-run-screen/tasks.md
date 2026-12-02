# Tasks

## 1. Tauri dialog plugin

- [x] 1.1 `tauri-plugin-dialog = "2"` を `src-tauri/Cargo.toml` に追加し、`cargo build --manifest-path src-tauri/Cargo.toml` が通ることを確認する
- [x] 1.2 `select_folder` Tauri command を追加し、フォルダダイアログで選択したパスを返すことを確認する (cargo build)

## 2. Run.svelte 画面

- [x] 2.1 `frontend/src/Run.svelte` を作成し、出力フォルダ入力 + フォルダダイアログボタン + URL 入力エリア + コマンドプレビューが表示されることを確認する (npm run build)
- [x] 2.2 フォルダダイアログで選択したパスが入力欄に反映されることを確認する (手動: tauri dev で確認)
- [x] 2.3 URL 入力エリアが複数行スクロール可能であることを確認する (手動)
- [x] 2.4 コマンドプレビューがリアルタイムで更新されることを確認する (手動)

## 3. 画面遷移

- [x] 3.1 App.svelte で Options → Run の画面遷移を実装し、→ ボタンで Run 画面が表示されることを確認する (手動)
- [x] 3.2 Run 画面の ← ボタンで Options 画面に戻ることを確認する (手動)

## 4. 検証

- [x] 4.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 4.2 `cargo tauri dev` で Run 画面が表示され、フォルダダイアログが動作することを確認する (手動)
- [x] 4.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.