# Design

## Context

- GUI は Svelte 5 + Tailwind 4 の SPA。画面は `screen` state で切り替え。
- `App.svelte` が `optionsCommand` と `runArgv` を保持。`urls` と `outputFolder` は `Run.svelte` のローカル state で、画面遷移時に unmount されてリセットされる。
- `Options.svelte` の戻るボタンは `window.history.back()` を呼んでいるが、SPA では機能しない。
- `Execution.svelte` の戻るボタンは `onBack` を呼んでいるが、実行中の戻りで不整合が起きる。
- `Execution.svelte` の "最初に戻る" は `viewport.scrollTop = 0` だが、`autoScroll` が true のままで機能しない。
- `Bootstrap.svelte` は `min-h-screen` でスクロール可能。

## Goals / Non-Goals

**Goals:**
- 全画面が画面内に収まる SPA（スクロールなし）
- ナビゲーションボタンが正しく機能する
- Run の入力が画面遷移後も保持される
- Execution から戻れないようにする

**Non-Goals:**
- バックエンドの変更
- 画面数の増減

## Decisions

### D1: App.svelte で urls/outputFolder を state として保持

`App.svelte` に `runUrls` と `runOutputFolder` を `$state` として追加し、`Run.svelte` に bind する。画面遷移後も state が維持される。

### D2: Options の戻るボタンを `onback` prop に変更

`Options.svelte` に `onback` prop を追加。App.svelte で `screen = 'bootstrap'` に設定。Bootstrap は完了状態を表示するので再実行しない。

### D3: Execution の戻るボタン削除

`Execution.svelte` から戻るボタンを削除。`onBack` prop も削除。

### D4: "最初に戻る" の修正

`scrollToTop` で `viewport.scrollTo({ top: 0, behavior: 'smooth' })` を呼び、`autoScroll = false` に設定する。`showBackToTop` が true のときのみ表示。

### D5: Bootstrap の SPA 化

`min-h-screen` → `h-screen overflow-hidden`。runtime info は ScrollArea で内部スクロール。

### D6: Run 画面名の変更

"Run" → "実行設定" に変更。

## Risks / Trade-offs

- [Risk] Bootstrap 画面が画面に収まらない場合がある → Mitigation: ScrollArea で内部スクロール
- [Risk] Options から bootstrap に戻ると bootstrap が再実行されない → Mitigation: 完了状態を表示

## Migration Plan

1. App.svelte に state を追加
2. 各画面を修正
3. build + svelte-check で検証
4. tauri:dev smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-navigation-and-layout-fix\design.md