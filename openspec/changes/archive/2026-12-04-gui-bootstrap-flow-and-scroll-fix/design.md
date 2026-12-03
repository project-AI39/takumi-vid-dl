# Design

## Context

- Bootstrap が完了すると `bootstrap-done` イベントを dispatch し、App.svelte が screen='options' に自動遷移する
- Options の戻るボタンで bootstrap に遷移すると Bootstrap が再マウントされ、onMount で bootstrap が再実行される
- Bootstrap の confetti/fade-in/staggered animation が邪魔
- Execution の "最初に戻る" はログ先頭スクロールだが、ユーザーはコマンド画面（Options）に戻りたい

## Goals / Non-Goals

**Goals:**
- Bootstrap が1ページに収まる SPA
- bootstrap 完了後に自動遷移せず、ユーザーが "次へ" を押して遷移
- bootstrap の再実行防止（Options に戻るボタンなし）
- Bootstrap の演出削除
- Execution の "最初に戻る" → "コマンド画面に戻る"

**Non-Goals:**
- バックエンドの変更
- 画面数の増減

## Decisions

### D1: Bootstrap の自動遷移を停止

`bootstrap-done` イベントの dispatch を削除。代わりに "次へ" ボタンを追加し、押すと `screen = 'options'` に遷移。

### D2: Bootstrap の演出削除

confetti、fade-in、staggered animation を削除。

### D3: Options の戻る/再チェックボタン削除

Options に戻るボタンと再チェックボタンを削除。bootstrap の再実行は不可能にする。

### D4: Execution の "最初に戻る" → "コマンド画面に戻る"

ボタンテキストを変更し、onclick で `screen = 'options'` に遷移。

### D5: Bootstrap の SPA 化

`h-screen overflow-hidden` + コンパクトレイアウト。

## Risks / Trade-offs

- [Risk] Bootstrap が画面に収まらない → Mitigation: コンパクトレイアウト + ScrollArea
- [Risk] bootstrap 完了後にユーザーが次へを押さない → Mitigation: ボタンを明確に表示

## Migration Plan

1. App.svelte の bootstrap-done ハンドラを削除
2. Bootstrap.svelte を修正
3. Options.svelte を修正
4. Execution.svelte を修正
5. build + svelte-check 検証
6. tauri:dev smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-flow-and-scroll-fix\design.md