# Proposal

## Why

Options ページの次の画面として、出力フォルダ指定 + URL 入力 + 実行コマンドプレビューを 1 画面にまとめる。CLI に不慣れなユーザーが GUI でダウンロードコマンドを組み立てられるようにする。

## What Changes

- `frontend/src/Run.svelte` (新規) を作成する。
  - 上: 出力フォルダ入力欄 + フォルダダイアログボタン (選択結果を入力欄に反映)
  - 中: URL 入力エリア (複数行、スクロール可能)
  - 下: 実行コマンドプレビュー (オプション + 出力フォルダ + URL)
- Tauri command `select_folder` を追加 (フォルダダイアログ)。
- App.svelte に画面遷移 (Options → Run) を追加する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure UI, skip_specs: true)。

## Impact

- Affected code: `frontend/src/Run.svelte` (新規), `frontend/src/App.svelte` (画面遷移), `src-tauri/src/lib.rs` (select_folder command)。
- Dependencies: 既存 (Tauri 2 dialog plugin が必要な場合あり)。
- Unchanged: Rust コア (core/startup/video/infra)。