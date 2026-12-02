# Tasks

## 1. package.json の整理

- [x] 1.1 `package.json` の scripts を `dev` / `build:debug` / `build:release` / `tauri:dev` / `tauri:build` / `build` の 6 つに整理し、各コマンドが動作することを確認する
- [x] 1.2 `npm run dev` で Vite + Tauri が同時起動することを確認する (手動)

## 2. README の更新

- [x] 2.1 README に「開発」「ビルド」「実行」の 3 セクションを追記し、手順どおりにビルドできることを確認する (手動)

## 3. 検証

- [x] 3.1 `npm run build:debug` が exit 0 で完了することを確認する (手動)
- [ ] 3.2 `npm run build:release` が exit 0 で完了することを確認する (手動: 未実行)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.