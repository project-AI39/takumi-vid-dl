# Tasks

## 1. 参照の全件列挙と移動

- [x] 1.1 `src-tauri` と `crates/` の repo 横断 grep で参照を全件列挙し、design D4 の一覧と突合して漏れが無いこと
- [x] 1.2 `git mv src-tauri backend` と `git mv crates/takumi-vid-dl/src/* backend/src/` を行い、`backend/Cargo.toml` を統合 (deps 重複解消) して `cargo test --workspace` が緑であること (テスト内容の変更なし)
- [x] 1.3 `use takumi_vid_dl::` → `use crate::` と `main.rs` の1行を置換し、`cargo clippy --all-targets` が警告 0 であること

## 2. 参照更新と削除

- [x] 2.1 root `Cargo.toml`・`package.json`・README・`backend/.gitignore` を更新し、`archive/` を `git rm -r`、`tauri-dev.log` を削除して `git status` が想定どおりであること
- [x] 2.2 `cargo build --workspace` と `npm --prefix frontend run build` が exit 0 であり、`npx tauri info` が root から config を解決できること

## 3. Tauri 疎通と統合検証

- [x] 3.1 `npm run tauri:dev` の起動 smoke (ウィンドウ表示 + bootstrap 進行) が通ること。失敗時は design の代替案 (改名見送り) に切り替えること
- [x] 3.2 `cargo fmt --check`、`cargo test --workspace`、`openspec validate --all --strict` がすべて exit 0 であること

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
