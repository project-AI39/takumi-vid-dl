# Tasks

## 1. Tauri バイナリの CLI モード分岐

- [x] 1.1 `src-tauri/src/main.rs` に CLI 引数検出を追加し、args present → CLI モード、args empty → Tauri GUI を起動することを確認する (cargo build OK)
- [x] 1.2 CLI モード時に `AllocConsole()` で console を確保し、stdout/stderr が出力されることを確認する (手動: `--version` OK)

## 2. ビルド/実行の整理

- [x] 2.1 ルート `package.json` を作成し、`dev` / `build` / `tauri:dev` / `tauri:build` / `cli:build` / `cli:run` スクリプトを定義して `npm run` で実行できることを確認する
- [x] 2.2 README にビルド/実行手順を記載し、手順どおりにビルドできることを確認する (手動)

## 3. 検証

- [x] 3.1 `cargo build --bin takumi-vid-dl` (CLI) が exit 0 で完了することを確認する
- [x] 3.2 `cargo build --manifest-path src-tauri/Cargo.toml` (Tauri) が exit 0 で完了することを確認する
- [x] 3.3 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.4 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.