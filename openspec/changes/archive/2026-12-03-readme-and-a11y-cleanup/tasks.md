# Tasks

## 1. README の書き直し

- [x] 1.1 README.md を Tauri GUI を primary entry point として書き直し、古い CLI バイナリの参照を削除する (手動確認)
- [x] 1.2 ビルド/実行手順 (3 モード) を README に記載する (手動確認)

## 2. a11y 警告の解消

- [x] 2.1 Options.svelte に label なし (a11y 警告なし) (npm run build)
- [x] 2.2 Run.svelte の label に `for` 属性を追加する (npm run build)
- [x] 2.3 overlay div の a11y 警告を解消する (svelte-ignore + role/tabindex) (npm run build)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了し、a11y 警告が 0 になることを確認する
- [x] 3.2 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.