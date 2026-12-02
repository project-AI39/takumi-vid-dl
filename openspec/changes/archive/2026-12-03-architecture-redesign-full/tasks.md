# Tasks

## 1. 死コードの利用確認と削除

- [x] 1.1 `greet` の repo 横断 grep で呼出しゼロを再確認し、`src-tauri/src/lib.rs` から command 登録ごと削除して `cargo build --manifest-path src-tauri/Cargo.toml` が exit 0 であること
- [x] 1.2 `Run.svelte` の `navMsg` 宣言を削除し、`npm --prefix frontend run build` が exit 0 であること

## 2. 構造重複の集約

- [x] 2.1 `impl From<cli::Args> for video::DownloadRequest` を追加して `app::download_request` の手書 copy を置換し、`cargo test -p takumi-vid-dl` が緑であること (既存テストの変更なし)
- [x] 2.2 `startup::result_rows` 側の Copyright 除去を素通しにして `display_value()` に一本化し、`cargo test -p takumi-vid-dl ui::` の golden 差分がゼロであること

## 3. 検証順序の前出し

- [x] 3.1 `workspace::discover` 内の asset 名空検査を mkdir 系より前に移し、`cargo test -p takumi-vid-dl` が緑であること

## 4. 統合検証

- [x] 4.1 `cargo fmt --check`、`cargo clippy --all-targets` (警告 0)、`cargo test --workspace`、`npm --prefix frontend run build`、`openspec validate --all --strict` がすべて exit 0 であること

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
- `architecture-consolidation` (0/6, 同範囲) は本 change の archive 時に破棄すること。
