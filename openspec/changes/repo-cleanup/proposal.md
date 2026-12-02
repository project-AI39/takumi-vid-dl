# Proposal

## Why

Tauri foundation 導入後のリポジトリに、Vite scaffold の残骸 (Counter.svelte, デフォルト assets) と一時ファイル (tauri-dev.log) が残っている。git status を清潔にし、コミット可能な状態にする。

## What Changes

- `frontend/src/lib/Counter.svelte` を削除する。
- `frontend/src/assets/` のデフォルト画像 (hero.png, svelte.svg, vite.svg) を削除する。
- `frontend/public/icons.svg` を削除する (未使用)。
- ルート `.gitignore` に `*.log` を追加する (tauri-dev.log 等)。
- 明示的に保持するもの: `archive/` (旧 Tauri/React アプリ), 未追跡 `.webm` (実ダウンロード成果物), `docs/yt-dlp_README.md` (gitignored)。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure cleanup / tooling)。

## Impact

- Affected: `frontend/src/lib/`, `frontend/src/assets/`, `frontend/public/`, `.gitignore`。
- Unchanged: Rust コア、Tauri バックエンド、OpenSpec specs。
- `skip_specs: true` (spec-level behavior change なし)。