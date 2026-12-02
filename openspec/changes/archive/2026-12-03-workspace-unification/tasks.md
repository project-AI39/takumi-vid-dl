# Tasks

## 1. workspace 構成

- [x] 1.1 ルート `Cargo.toml` に `[workspace]` を追加し、`cargo build` が全 member をビルドすることを確認する
- [x] 1.2 `src-tauri/Cargo.toml` の `takumi-vid-dl = { path = ".." }` が workspace 内で正常に解決することを確認する (cargo build)

## 2. default-run 設定

- [x] 2.1 `[workspace]` に `default-run` は不要 (Tauri バイナリが唯一の bin)。`cargo run` は `cargo run --bin takumi-vid-dl-gui` で起動することを確認する (手動)

## 3. 検証

- [x] 3.1 `cargo build` (workspace) が exit 0 で完了し、単一の `target/` に成果物が生成されることを確認する
- [x] 3.2 `npm run tauri:dev` が正常に動作することを確認する (手動)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.