# Proposal

## Why

GUI の画面遷移で複数の問題がある: Bootstrap がスクロール画面で1ページに収まらない、Options の戻るボタンで bootstrap が再実行されてエラーになる、Bootstrap の無駄な演出、Execution の "最初に戻る" の意図が違う。

## What Changes

- Bootstrap を SPA 化（h-screen overflow-hidden、コンパクトレイアウト、演出削除）
- bootstrap の再実行を防止（完了後は Options に遷移、再チェックは手動ボタン）
- Options の戻るボタンを削除し、"再チェック" ボタンを追加
- Execution の "最初に戻る" を「コマンド画面に戻る」に変更（screen='run' に遷移）

## Capabilities

### Modified Capabilities

- `gui-wizard`: Bootstrap 再実行防止、Options に戻るボタンなし + 再チェックボタン、Execution の戻る/スクロールボタン変更

## Impact

- `frontend/src/App.svelte`（bootstrap 状態管理）
- `frontend/src/Bootstrap.svelte`（SPA 化、演出削除）
- `frontend/src/Options.svelte`（戻る→再チェック）
- `frontend/src/Execution.svelte`（ボタン変更）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-stability-and-ux-fix\proposal.md