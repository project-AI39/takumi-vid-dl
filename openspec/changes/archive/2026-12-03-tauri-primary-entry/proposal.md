# Proposal

## Why

現在、CLI バイナリ (`src/main.rs`) と Tauri バイナリ (`src-tauri/`) が別々に存在し、ユーザーが「引数あり → CLI、引数なし → GUI」という関係を理解しにくい。Tauri バイナリが両モードをカバーする primary エントリポイントとして機能するように整理する。

## What Changes

- `src/main.rs` (CLI バイナリ) を削除し、`src-tauri/src/main.rs` を唯一のエントリポイントにする。
- `Cargo.toml` の `[[bin]]` 定義を削除する (src-tauri が独立クレート)。
- `package.json` の `cli:build` / `cli:run` スクリプトを `tauri:dev` / `tauri:build` に統合する。
- README のビルド/実行手順を Tauri バイナリベースに更新する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure tooling/refactor, skip_specs: true)。

## Impact

- Affected code: `src/main.rs` (削除), `Cargo.toml`, `package.json`, `README.md`。
- Unchanged: `src/` の Rust ライブラリ (core/startup/video/infra/app/cli)、`src-tauri/`、`frontend/`。
- **BREAKING**: `cargo run --bin takumi-vid-dl` は使えなくなる。代わりに `cargo run --manifest-path src-tauri/Cargo.toml` または `npm run tauri:dev` を使用。