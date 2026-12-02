# Design

## Context

See `proposal.md` - Why. Tauri event `progress` で `ProgressEvent` がストリームされる。フロントエンドは `listen('progress', ...)` で受信し、ProgressState を更新する。

## Goals / Non-Goals

**Goals:**
- Bootstrap 画面を Svelte 5 で実装し、8 段階 + Runtime 情報 + READY/FAILED を表示する。
- bootstrap 完了後に Options 画面へ自動遷移する。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- Logo のピクセルアート (後続 change)。

## Decisions

### D1: ProgressState の管理

Svelte 5 の `$state` で ProgressState を管理。`listen('progress', (e) => { state = e.payload })` で更新。

### D2: ロゴ表示

スペースが余る場合 (height > 400px) のみ「匠 video downloader」を表示。CSS の `@media (min-height: 400px)` で制御。

### D3: 画面遷移

bootstrap 完了 (Finished イベント受信) 後、2 秒待ってから Options 画面へ遷移。または「次へ」ボタンで手動遷移。

## Risks / Trade-offs

- [ProgressEvent の型] → Rust 側で serde::Serialize 済み。Svelte 側で interface を定義。

## Open Questions

なし。