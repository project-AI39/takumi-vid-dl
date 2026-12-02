# Tasks

## 1. Bootstrap.svelte 画面

- [x] 1.1 `frontend/src/Bootstrap.svelte` を作成し、「匠 video downloader」ロゴ + 8 段階進捗 + Runtime 情報 + READY/FAILED が表示されることを確認する (npm run build)
- [x] 1.2 Tauri event `progress` を subscribe し、ProgressState をリアルタイムで反映することを確認する (手動: browse で確認)
- [x] 1.3 bootstrap 完了後に Options 画面へ自動遷移することを確認する (手動: browse で確認)

## 2. App.svelte 画面遷移

- [x] 2.1 App.svelte で Bootstrap → Options の画面遷移を実装し、bootstrap 完了後に Options が表示されることを確認する (手動: browse で確認)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 `cargo tauri dev` で Bootstrap 画面が表示され、8 段階が進捗することを確認する (手動)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.