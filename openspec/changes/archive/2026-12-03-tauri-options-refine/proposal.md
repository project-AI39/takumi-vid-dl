# Proposal

## Why

現在の Options ページ (tauri-options-screen) は単純な overlay + scroll で実装されているが、提供された HTML モックアップはより洗練されたレイアウト (コマンドエリア + 2 ポップアップ: スクロール可能なプリセット一覧 + 仮想スクロールのテンプレート一覧) を示している。このモックアップに合わせてレイアウトと挙動を洗練する。

## What Changes

- `frontend/src/Options.svelte` のレイアウトを HTML モックアップに合わせて再構成する。
- プリセット一覧ポップアップ: スクロール可能なリスト (title + 複数行 desc + 確定ボタン)。
- テンプレート一覧ポップアップ: 仮想スクロール (1000 件、viewport ±2 バッファ、固定高さ 54px)。
- 確定ボタンでコマンド入力欄へ追記し、ポップアップを閉じる。
- オーバーレイ背景クリックでポップアップを閉じる。
- `gui-wizard` capability の Options ページ requirement を更新する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `gui-wizard`: Options ページのレイアウトとポップアップ挙動を HTML モックアップに合わせて更新する。

## Impact

- Affected code: `frontend/src/Options.svelte` (レイアウト再構成)。
- Dependencies: 既存 (Svelte 5, Tailwind 4, shadcn-svelte)。新規依存なし。
- Unchanged: Rust コア、Tauri commands、CLI ルート。