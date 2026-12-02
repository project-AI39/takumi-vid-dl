# Tasks

## 1. scaffold 残骸の除去

- [x] 1.1 `frontend/src/lib/Counter.svelte` を削除し、参照箇所がないことを確認する
- [x] 1.2 `frontend/src/assets/` のデフォルト画像 (hero.png, svelte.svg, vite.svg) を削除し、参照箇所がないことを確認する
- [x] 1.3 `frontend/public/icons.svg` を削除し、参照箇所がないことを確認する

## 2. .gitignore の更新

- [x] 2.1 ルート `.gitignore` に `*.log` を追加し、`git status` で *.log が untracked に表示されないことを確認する

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 `openspec validate --all --strict` が pass することを確認する