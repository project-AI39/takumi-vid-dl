# Proposal

## Why

Tauri が後付けされたため、root `Cargo.toml` が `[workspace]` と `[package]` を兼務し、edition 分裂 (2021/2024)、`Cargo.lock` 二重化、npm 相対 path のゆれ (`frontend` vs `../frontend`)、`src` 三重衝突が発生している。ビルド入口が曖昧なままでは変更のたびに波及確認が必要になる。今、Tauri 前提の配置に正す必要がある。

## What Changes

- Root `Cargo.toml` を virtual manifest 化 (`[workspace]` のみ。`members = ["crates/*", "src-tauri"]`)。**BREAKING**: root での `cargo build` はバイナリを出さなくなる (workspace 全体ビルドになる)。
- Rust コア (`src/` 全体 + root `[package]` 宣言) を `crates/takumi-vid-dl/` へ移動。クレート名・API (`takumi_vid_dl::`) は不変。
- edition を 2024 に統一 (core 側を引き上げ)。
- `Cargo.lock` を root の 1 個に統一。`src-tauri/Cargo.lock` を削除。
- `src-tauri` の `takumi-vid-dl = { path = ".." }` を `{ path = "../crates/takumi-vid-dl" }` に修正。`frontendDist`/`beforeDevCommand`/`beforeBuildCommand` の相対基準を統一し根拠をコメント化。
- `src-tauri/.gitignore` の死ルール (`/target/`) を修正。`frontend/` は現位置を維持。
- `cli::Args` と `video::DownloadRequest` の構造重複は解消しない (規則一本化済みのため対象外)。

## Capabilities

### New Capabilities

- なし (新規の永続的振舞いは導入しない)。

### Modified Capabilities

- `cli-foundation`: ビルド入口の変更。root `cargo build` で `takumi-vid-dl` バイナリが出る契約を、workspace ビルドで単一バイナリ `takumi-vid-dl-gui` が出る契約に改める。起動・終了・ASCII 契約自体は不変。

## Impact

- 影響: `Cargo.toml` (root)、`crates/takumi-vid-dl/` (移動)、`src-tauri/Cargo.toml` (path 参照・edition は不変)、`src-tauri/tauri.conf.json` (path 表記)、`.gitignore` 類、`README.md` ビルド章、CI があれば CI 定義。Rust API・Tauri command・wire 形式・state 形式は不変。
- 依存追加なし。`archive/`・`docs/yt-dlp_README.md` は対象外。
