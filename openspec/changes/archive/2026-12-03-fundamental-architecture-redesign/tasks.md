# Tasks

## 1. Rust コアの移動

- [x] 1.1 `src/**` を `crates/takumi-vid-dl/` へ移動し `cargo test -p takumi-vid-dl` が緑であること
- [x] 1.2 移動後の旧 `src/` 残存が無いことを `git status` で確認し、残存参照 (`path = ".."` 単独) が無いことを grep で確認すること

## 2. ワークスペースと版の統一

- [x] 2.1 root `Cargo.toml` を virtual manifest 化 (`members = ["crates/*", "src-tauri"]`) し `cargo build --workspace` が exit 0 であること
- [x] 2.2 core の edition を 2024 に引き上げ `cargo clippy --all-targets` が警告 0 であること
- [x] 2.3 `src-tauri/Cargo.lock` を削除して root lock に一本化し `cargo test --workspace` が緑であること

## 3. Tauri 境界とドキュメント

- [x] 3.1 `src-tauri/Cargo.toml` の path 参照を `../crates/takumi-vid-dl` に修正し `cargo build --manifest-path src-tauri/Cargo.toml` が exit 0 であること
- [x] 3.2 `tauri.conf.json` の `--prefix` 基準を統一して根拠コメントを残し `npm --prefix frontend run build` が exit 0 であること
- [x] 3.3 `src-tauri/.gitignore` の死ルールを修正し `frontend/.gitignore` の dist 扱いを読取確認して記録すること (frontend/.gitignore:11 `dist` で ignore 済み)
- [x] 3.4 `README.md` ビルド章を単一バイナリ・workspace 手順に更新し記載コマンドがそのまま実行できること

## 4. 統合検証

- [x] 4.1 `cargo fmt --check`、`cargo test --workspace`、`npm --prefix frontend run build`、`openspec validate --all --strict` がすべて exit 0 であること

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
