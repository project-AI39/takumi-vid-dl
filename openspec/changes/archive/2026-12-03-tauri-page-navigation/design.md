# Design

## Context

See `proposal.md` - Why. 現在の Options.svelte では → ボタンが `disabled={!bootstrapDone}` になっている。ブラウザや bootstrap 未完了時にナビゲーションができない。

## Goals / Non-Goals

**Goals:**
- → ボタンを常に有効にし、bootstrap 未完了時は確認ダイアログを表示する。
- App.svelte の画面遷移が確実に動作するようにする。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- bootstrap ロジックの変更。

## Decisions

### D1: ナビゲーションの条件緩和

→ ボタンを常に有効にする。bootstrap 未完了時に押された場合は「bootstrap が未完了です。続行しますか?」の確認を表示し、OK なら遷移する。

### D2: 画面遷移の確実性

App.svelte で `screen` state を `$state` で管理し、`onnext` callback で遷移する。Options.svelte が `onnext` を受け取り、→ ボタン押下時に `onnext(command)` を呼ぶ。

### D3: ブラウザ互換

ブラウザ (Tauri なし) でもナビゲーションが動作するように、bootstrapDone の初期値を `true` にする (ブラウザでは bootstrap をスキップ)。

## Risks / Trade-offs

- [bootstrap 未完了での遷移] → Run 画面で bootstrap 未完了を表示し、Run ボタンを無効化する。

## Open Questions

なし。