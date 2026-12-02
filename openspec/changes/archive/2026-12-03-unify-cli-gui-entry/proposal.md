# Proposal

## Why

現在、CLI バイナリ (`src/main.rs`) と Tauri バイナリ (`src-tauri/`) が別々に存在し、ユーザーが「引数あり → CLI、引数なし → GUI」という関係を理解しにくい。ビルドコマンドや実行方法も分散している。単一エントリポイントに統合し、ビルド/実行を整理する。

## What Changes

- `src-tauri/src/main.rs` を修正し、起動時に CLI 引数を検出する。引数がある場合は CLI モード (tokio runtime で `app::run_cli` を実行)、ない場合は Tauri GUI を起動する。
- `src/main.rs` (CLI バイナリ) は残すが、`src-tauri` バイナリが両モードをカバーする primary エントリポイントとなる。
- ルート `package.json` を追加し、`npm run dev` / `npm run build` / `npm run tauri:dev` / `npm run tauri:build` スクリプトを定義する。
- `Cargo.toml` に `[[bin]]` の明示的な定義を追加する。
- README にビルド/実行手順を記載する (存在すれば更新)。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure tooling/refactor, skip_specs: true)。

## Impact

- Affected code: `src-tauri/src/main.rs`, `Cargo.toml`, 新規 `package.json`, `README.md`。
- Unchanged: `src/` の Rust ライブラリ (core/startup/video/infra/app/cli)、`frontend/`。
- Risk: Tauri バイナリで CLI モードを動かす場合、`windows_subsystem = "windows"` により console が出ない。CLI モード時は `AllocConsole()` で console を確保する必要がある。