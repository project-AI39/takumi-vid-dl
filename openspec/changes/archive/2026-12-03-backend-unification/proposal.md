# Proposal

## Why

`src-tauri` という名前は Tauri が後付けされた歴史の名残であり、現在の所有関係 (Tauri バックエンド + Rust コア統合) を表していない。`crates/` (1クレートのみ) との二重構造も、単一バイナリという現実に対して過剰である。root 直下を `frontend/` (Svelte) と `backend/` (Rust+Tauri 一体) に分ければ、配置がシステムの責任分担と一致する。

## What Changes

- `src-tauri/` を `backend/` に改名 (中身はそのまま移動)。Tauri CLI は `tauri.conf.json` の存在で解決するため名前は不問であることを公開ソースで確認済み。
- `crates/takumi-vid-dl/src/**` を `backend/src/` に統合し、`crates/` を廃止する。単一 Cargo package (`backend/`: `[lib]` + `[[bin]]` 暗黙) に戻し、root は member 1 件の workspace を維持する (`members = ["backend"]`)。
- `backend/Cargo.toml`: `[package]` 名 `takumi-vid-dl-gui` 維持、両クレートの deps を統合 (重複する `tokio`/`serde`/`serde_json` は一本化)、edition 2024 維持。
- `backend/src/lib.rs`: モジュール宣言を追加し、`use takumi_vid_dl::` を `use crate::` に置換する。`backend/src/main.rs`: `takumi_vid_dl::app::run()` を `app_lib::app::run()` に置換する (1行)。
- `tauri.conf.json`/`capabilities/`/`icons/`/`gen/`/`build.rs` は `backend/` 配下にそのまま移動 (内容不変。`frontendDist: ../frontend/dist` は sibling 関係が保たれるため不変)。
- `archive/` を `git rm -r` で削除する (tracked のみ、ignored 残留なしを確認済み。履歴には残る)。`tauri-dev.log` (ignored 実ファイル) を削除する。
- 参照更新: root `Cargo.toml` members、root `package.json` の manifest path、README のビルド章・配置章、`cli-foundation` spec 文言。
- **BREAKING** はなし (バイナリ名・起動方法・出力形式は不変)。ただし `cargo build --manifest-path src-tauri/Cargo.toml` のパスは `backend/Cargo.toml` に変わる (README 更新で案内)。

## Capabilities

### New Capabilities

- なし。

### Modified Capabilities

- `cli-foundation`: 「CLI バイナリのビルド」要求文中の所有関係の記述 (`crates/takumi-vid-dl` / `src-tauri`) を新配置 (`backend/` 単一 package) に更新する。ビルド成果物 (単一バイナリ `takumi-vid-dl-gui`、単一 `target/`) という振舞い自体は不変であり、文言の正確性維持が目的である。

## Impact

- 影響: `src-tauri/` → `backend/` (改名)、`crates/` → `backend/src/` に統合 (廃止)、root `Cargo.toml`・`package.json`・`README.md`・`src-tauri/.gitignore` → `backend/.gitignore`、spec 1 件の delta。
- 依存追加なし。Rust API (`app_lib::` 公開パスは維持の方針。`takumi_vid_dl::` Prefix が変わる点は design で扱う)・Tauri command・wire 形式・state 形式は不変。`frontend/`・`docs/`・`.agents/`・`openspec/` は不変。
- 既知の残存リスク: capabilities 解決の `src-tauri` 決め打ち報告 (2025-12)。design の検証はしごで実証する。
