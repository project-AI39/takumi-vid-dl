# Proposal

## Why

Options ページのデータ表示を洗練する。yt-dlp のオプションと詳細を取得し、1 行目がオプション名、2 行目以降が詳細説明として縦にリスト表示する。テンプレートは `.takumi-vid-dl/templates.txt` から読み込んで一覧表示する。

## What Changes

- `frontend/src/Options.svelte` のオプション一覧を「オプション名 + 詳細説明」の縦リストに再構成する。
- テンプレート一覧を `.takumi-vid-dl/templates.txt` から読み込んで表示する (既存 load_templates command を使用)。
- レイアウトを HTML モックアップの `.list-row` / `.list-content` / `.list-title` / `.list-desc` 構造に合わせる。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI refinement, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Options.svelte` (レイアウト再構成)。
- Dependencies: 既存。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。