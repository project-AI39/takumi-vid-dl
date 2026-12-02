# Design

## Context

See `proposal.md` - Why. Tauri バイナリ (`src-tauri/src/main.rs`) は既に CLI/GUI 両モードをサポートしている (unify-cli-gui-entry で実装済み)。`src/main.rs` (CLI バイナリ) は冗長。

## Goals / Non-Goals

**Goals:**
- `src/main.rs` を削除し、Tauri バイナリを唯一のエントリポイントにする。
- `package.json` と README を Tauri ベースに更新する。

**Non-Goals:**
- Rust ライブラリ (src/lib.rs, core/, startup/, video/, infra/, app.rs, cli.rs) の変更。
- frontend/ の変更。

## Decisions

### D1: src/main.rs の削除

`src/main.rs` を削除。`Cargo.toml` の `[[bin]]` 定義も削除 (lib のみ)。Tauri バイナリ (`src-tauri`) が唯一のエントリポイント。

- 代替案: src/main.rs を残す → 2 つのバイナリが混乱の元。除去が綺麗。

### D2: package.json の更新

`cli:build` / `cli:run` を削除。`tauri:dev` / `tauri:build` のみ残す。

### D3: README の更新

ビルド/実行手順を Tauri バイナリベースに書き換える。`cargo run --manifest-path src-tauri/Cargo.toml` と `npm run tauri:dev` / `npm run tauri:build` を案内。

## Risks / Trade-offs

- [BREAKING] `cargo run --bin takumi-vid-dl` が使えなくなる → README で案内。
- [Cargo.toml の [[bin]] 削除] → `cargo build` が lib のみビルド。CLI バイナリが欲しい場合は `cargo build --manifest-path src-tauri/Cargo.toml`。

## Open Questions

なし。