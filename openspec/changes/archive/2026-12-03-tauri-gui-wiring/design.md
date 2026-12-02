# Design

## Context

See `proposal.md` - Why. 現在の GUI は各画面が独立しており、Tauri command の invoke が不足している。配線 (wiring) を修正する。

## Goals / Non-Goals

**Goals:**
- Bootstrap.svelte で `invoke('bootstrap')` を呼び出す。
- Run.svelte の Run ボタンで `invoke('run_ytdlp')` を呼び出す。
- Execution.svelte で実行完了後に `showBackToTop = true` を設定する。
- Rust 側の `ResultRow` に `display_key` フィールドを追加する。
- Options.svelte の `listen` を try/catch で囲む。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- 実際のダウンロード実行のテスト (手動)。

## Decisions

### D1: invoke('bootstrap') の呼び出し

Bootstrap.svelte の `onMount` で `await invoke('bootstrap')` を呼ぶ。`invoke` は Promise を返し、完了後に `bootstrap-done` event が発火する (Rust 側で emit)。

### D2: invoke('run_ytdlp') の呼び出し

Run.svelte の Run ボタンで `invoke('run_ytdlp', { argv: command.split(/\s+/) })` を呼び、resolve 後に Execution 画面に遷移する。`log` event を listen して Execution 画面にログを表示する。

### D3: ResultRow.display_key

Rust 側の `ResultRow` に `display_key: String` フィールドを追加し、`ResultKey::label()` の値を設定する。serde で serialize する。フロントエンドは `row.display_key` を表示する。

### D4: listen の try/catch

Options.svelte の `onMount` で `listen` を try/catch で囲み、Tauri なし (ブラウザ) でも `fetch_ytdlp_help` / `load_templates` が実行されるようにする。

## Risks / Trade-offs

- [invoke のタイミング] → onMount で invoke を呼ぶと、Tauri runtime が準備できている必要がある。Tauri では onMount は webview が ready になった後に実行されるので問題ない。
- [ResultRow の変更] → `display_key` を追加すると既存のテストが壊れる可能性がある。テストを更新する。

## Open Questions

なし。