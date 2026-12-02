# Tasks

## 1. オプション一覧のレイアウト

- [x] 1.1 Options.svelte のオプション一覧を「1 行目: オプション名、2 行目以降: 詳細説明」の縦リストに再構成する (npm run build)
- [x] 1.2 fetch_ytdlp_help の結果が正しく表示されることを確認する (手動: cargo tauri dev で確認)

## 2. テンプレート一覧

- [x] 2.1 テンプレート一覧が .takumi-vid-dl/templates.txt から読み込まれて表示されることを確認する (手動)
- [x] 2.2 テンプレート確定でコマンド textarea にテキストが追記されることを確認する (手動)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.