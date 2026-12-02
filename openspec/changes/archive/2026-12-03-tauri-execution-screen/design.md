# Design

## Context

See `proposal.md` - Why. Tauri event `log` で `LogLine { text, stderr }` がストリームされる。フロントエンドは `listen('log', ...)` で受信し、ログ行を追記する。

## Goals / Non-Goals

**Goals:**
- Execution.svelte でログ行をスクロール表示する。
- 自動スクロール (チェックボックス on) と手動スクロール (チェックボックス off) を切り替える。
- 実行完了後に「最初に戻る」ボタンを表示する。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- 実際のダウンロード実行 (Run ボタン) は後続 change。

## Decisions

### D1: 自動スクロールの実装

`autoScroll` state (boolean, default true)。ログ追加時に `autoScroll` が true なら `scrollTop = scrollHeight` に設定。ユーザーが手動でスクロールしたら `autoScroll = false` にする (scroll イベントで `scrollTop + clientHeight < scrollHeight - 10` なら autoScroll = false)。

### D2: 「最初に戻る」ボタン

実行完了 (Run ボタン押下後、または `DownloadFinished` event 受信後) に `showBackToTop = true` にする。ボタン押下で `scrollTop = 0` にスクロール。

### D3: ログ行の表示

stderr 行は赤色、stdout 行はデフォルト色。等幅フォント (font-mono) で表示。

## Risks / Trade-offs

- [大量ログのパフォーマンス] → 仮想スクロールは不要 (yt-dlp のログは数千行程度)。通常のスクロールで十分。

## Open Questions

なし。