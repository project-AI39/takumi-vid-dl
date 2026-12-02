# Proposal

## Why

README が古い CLI バイナリ (`takumi-vid-dl`) の使い方を中心に書かれており、Tauri GUI が primary entry point になった現在の構成と乖離している。また、Svelte の a11y 警告 (label, click handler) が残っている。

## What Changes

- `README.md` を全面書き直し: Tauri GUI を primary entry point として記載。ビルド/実行手順を 3 モード (dev/build:debug/build:release) に整理。
- `frontend/src/Options.svelte` の a11y 警告を解消: overlay div に `role="button"` + `tabindex="0"` + `onkeydown` を追加 (既に追加済み)。label に `for` 属性を追加。
- `frontend/src/Run.svelte` の label に `for` 属性を追加。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure docs/tooling, skip_specs: true)。

## Impact

- Affected code: `README.md`, `frontend/src/Options.svelte`, `frontend/src/Run.svelte`。
- Dependencies: 既存。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。