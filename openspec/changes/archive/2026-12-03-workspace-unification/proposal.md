# Proposal

## Why

`src-tauri/target/` と `target/` の 2 つのビルドディレクトリが存在し、どちらのバイナリを実行すべきか混乱する。Cargo workspace で統一し、単一の `target/` ディレクトリでビルドする。

## What Changes

- ルート `Cargo.toml` に `[workspace]` を追加し、`src-tauri` を member にする。
- `src-tauri/Cargo.toml` の `takumi-vid-dl = { path = ".." }` を workspace 依存に変更する。
- `package.json` の scripts を `cargo build` (workspace) ベースに更新する。
- README のビルド手順を更新する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure tooling, skip_specs: true)。

## Impact

- Affected code: `Cargo.toml`, `src-tauri/Cargo.toml`, `package.json`, `README.md`。
- Unchanged: `src/` の Rust ライブラリ、`frontend/`、`src-tauri/src/`。
- **BREAKING**: ビルドコマンドが `cargo build` (workspace) に統一される。`cargo build --manifest-path src-tauri/Cargo.toml` は引き続き使える。