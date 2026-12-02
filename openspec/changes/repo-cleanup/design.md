# Design

## Context

See `proposal.md` - Why. 純粋なリポジトリ整理 (tooling/docs)。spec-level behavior change なし。

## Goals / Non-Goals

**Goals:**
- Vite scaffold の残骸ファイルを除去する。
- `.gitignore` に `*.log` を追加する。

**Non-Goals:**
- `archive/` (旧 Tauri/React アプリ) は保持。
- 未追跡 `.webm` は保持。
- `docs/yt-dlp_README.md` (gitignored) は保持。

## Decisions

### D1: 削除対象

`frontend/src/lib/Counter.svelte`, `frontend/src/assets/{hero.png,svelte.svg,vite.svg}`, `frontend/public/icons.svg`。これらは Vite scaffold のデフォルトで、App.svelte から参照されていない。

### D2: .gitignore 追加

ルート `.gitignore` に `*.log` を追加 (tauri-dev.log 等)。

## Risks / Trade-offs

- [誤削除] → 削除前に参照箇所を grep で確認する。App.svelte から参照されていないことを確認済み。

## Open Questions

なし。