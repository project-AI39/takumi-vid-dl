# Proposal

## Why

`openspec list --specs` は7 capability を返すが、うち3つは2026-11-27の1回限りのリリース作業を記録したもので、対応する `scripts/` は commit `6130217` で削除済みである。spec は現在のシステムが満たす挙動を表明するものなので、実装が存在しない1回限りの手順を残すと capability 一覧が実態と乖離する。

## What Changes

- `runtime-staging`、`runtime-packaging`、`release-publishing` の3 spec を main spec セットから削除する
- 各 capability の履歴は `openspec/changes/archive/2026-11-27-*` に残し、削除される要件の記録を失わないようにする
- 残る4 spec（`cli-foundation`、`cli-progress-display`、`runtime-bootstrap`、`runtime-version-reporting`）は現行 CLI の挙動を表すため維持する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `runtime-staging`: capability 自体を削除する
- `runtime-packaging`: capability 自体を削除する
- `release-publishing`: capability 自体を削除する

## Impact

- 削除: `openspec/specs/runtime-staging/`、`openspec/specs/runtime-packaging/`、`openspec/specs/release-publishing/`
- `openspec validate --all --strict` の対象が7 spec から4 spec へ減る
- アプリ本体・CI・ダウンロード実装への変更はなし
