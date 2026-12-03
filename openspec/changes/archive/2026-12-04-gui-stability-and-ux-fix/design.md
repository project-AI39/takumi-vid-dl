# Design

## Context

- Bootstrap が `onMount` で `invoke('bootstrap')` を呼ぶため、画面遷移のたびに再実行される
- 高速に行き来すると複数の bootstrap が並行実行されてエラーになる
- Bootstrap の confetti/fade-in/staggered animation が邪魔
- Execution の "最初に戻る" はログ先頭スクロールだが、ユーザーは「コマンド画面に戻る」を期待

## Goals / Non-Goals

**Goals:**
- Bootstrap が1ページに収まる SPA
- bootstrap の再実行防止（手動「再チェック」ボタンで再実行）
- Execution の "最初に戻る" を「コマンド画面に戻る」に変更

**Non-Goals:**
- バックエンド変更
- 画面数の増減

## Decisions

### D1: bootstrap 実行を App.svelte で管理

App.svelte に `bootstrapDone` state を追加。Bootstrap コンポーネントは `bootstrapDone` を prop として受け取り、完了後は表示のみ。再チェックボタンで `bootstrapDone = false` にして再実行。

### D2: Options の戻るボタン削除 + 再チェックボタン

Options から戻るボタンを削除。"再チェック" ボタンを追加し、押すと `screen = 'bootstrap'` + `bootstrapDone = false`。

### D3: Bootstrap の演出削除

confetti、fade-in、staggered animation を削除。シンプルな表示。

### D4: Execution のボタン変更

"最初に戻る" → "コマンド画面に戻る"（`onBack` を呼んで screen='run' に遷移）。戻るボタンは削除済み。

## Risks / Trade-offs

- [Risk] Bootstrap が画面に収まらない → Mitigation: コンパクトレイアウト + ScrollArea
- [Risk] 再チェック中に画面遷移 → Mitigation: bootstrap 中はボタン無効化

## Migration Plan

1. App.svelte に bootstrapDone state 追加
2. Bootstrap/Options/Execution を修正
3. build + svelte-check 検証
4. tauri:dev smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-stability-and-ux-fix\design.md