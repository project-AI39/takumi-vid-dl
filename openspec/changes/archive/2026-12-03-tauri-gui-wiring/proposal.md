# Proposal

## Why

エンドツーエンドのフロー確認で、以下の重大な問題が見つかった: bootstrap が GUI で実行されない (invoke 未呼び出し)、run_ytdlp が実行されない (invoke 未呼び出し)、showBackToTop が Tauri モードで設定されない、ResultRow.key の表示ラベルが CLI と不一致。これらの配線 (wiring) を修正する。

## What Changes

- `Bootstrap.svelte` で `invoke('bootstrap')` を呼び出す。
- `Run.svelte` の ▶ Run ボタンで `invoke('run_ytdlp', ...)` を呼び出す。
- `Execution.svelte` で実行完了後に `showBackToTop = true` を設定する (invoke resolve 後)。
- `ResultRow` に `display_key` フィールドを追加 (Rust 側) し、GUI の Runtime 行ラベルを CLI と一致させる。
- `Options.svelte` の `listen` を try/catch で囲む。
- `Options.svelte` の不要な `bootstrap-done` リスナーを削除し、`bootstrapDone` の初期値を `true` にする。
- `Run.svelte` の `onrun` prop を使用して Execution 画面に遷移する。
- a11y 警告を解消する (overlay div に role/tabindex)。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure wiring fix, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Bootstrap.svelte`, `frontend/src/Options.svelte`, `frontend/src/Run.svelte`, `frontend/src/Execution.svelte`, `src/core/result.rs`, `src-tauri/src/lib.rs`。
- Dependencies: 既存。新規依存なし。
- Unchanged: Rust コア (core/startup/video/infra) のロジック。