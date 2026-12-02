# Tasks

## 1. beforeDevCommand の修正

- [x] 1.1 `src-tauri/tauri.conf.json` の `beforeDevCommand` を `npm --prefix frontend run dev` に変更し、`npm run tauri:dev` 一発で Vite + Tauri が起動することを確認する (手動)

## 2. package.json の整理

- [x] 2.1 `package.json` の scripts を `dev` / `build` / `tauri:dev` / `tauri:build` の 4 つに整理し、各コマンドが動作することを確認する (手動)

## 3. README の更新

- [x] 3.1 README に「開発」「ビルド」「実行」の 3 セクションを追記し、手順どおりにビルドできることを確認する (手動)

## 4. 検証

- [x] 4.1 `npm run tauri:dev` で Vite + Tauri が同時起動し、GUI が表示されることを確認する (手動)
- [ ] 4.2 `npm run tauri:build` で release バイナリがビルドされることを確認する (手動: 未実行)
- [x] 4.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.