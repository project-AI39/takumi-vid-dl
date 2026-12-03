# Proposal

## Why

Bootstrap 画面がまだ1ページに収まっていない。Options の戻る/再チェックボタンで bootstrap が再実行されてエラーになる。Bootstrap の演出が邪魔。Execution の "最初に戻る" がログ先頭スクロールで、ユーザーはコマンド画面に戻りたい。

## What Changes

- Bootstrap を SPA 化（コンパクトレイアウト、演出削除、次へボタン追加、自動遷移停止）
- Options の戻る/再チェックボタンを削除
- Execution の "最初に戻る" → "コマンド画面に戻る"（screen='options' に遷移）

## Capabilities

### Modified Capabilities

- `gui-wizard`: Bootstrap SPA 化 + 次へボタン、Options の戻る/再チェック削除、Execution ボタン変更

## Impact

- `frontend/src/App.svelte`
- `frontend/src/Bootstrap.svelte`
- `frontend/src/Options.svelte`
- `frontend/src/Execution.svelte`
- `openspec/specs/gui-wizard/spec.md`（delta spec）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-flow-and-scroll-fix\proposal.md