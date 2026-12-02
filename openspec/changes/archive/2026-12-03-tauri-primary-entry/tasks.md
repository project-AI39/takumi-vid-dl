# Tasks

## 1. エントリポイントの統合

- [x] 1.1 `src/main.rs` を削除し、`Cargo.toml` の `[[bin]]` 定義を削除して `cargo build` が lib のみビルドすることを確認する
- [x] 1.2 `src-tauri/src/main.rs` が唯一のエントリポイントとして CLI/GUI 両モードをサポートすることを確認する (手動: `--version` と GUI 起動)

## 2. ビルド/実行の整理

- [x] 2.1 `package.json` の `cli:build` / `cli:run` を削除し、`tauri:dev` / `tauri:build` のみ残して `npm run` で実行できることを確認する
- [x] 2.2 README のビルド/実行手順を Tauri バイナリベースに更新し、手順どおりにビルドできることを確認する (手動)

## 3. 検証

- [x] 3.1 `cargo build --manifest-path src-tauri/Cargo.toml` が exit 0 で完了することを確認する
- [x] 3.2 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.3 Tauri バイナリで CLI モード (`--version`) と GUI モード (引数なし) が動作することを確認する (手動)
- [x] 3.4 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.