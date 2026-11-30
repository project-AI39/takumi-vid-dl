# Tasks

## 1. TUI ディレクトリの削除

- [ ] 1.1 `src/ui/tui/` ディレクトリを物理削除する。verify: ディレクトリが存在しないこと
- [ ] 1.2 `src/ui.rs` の `pub mod tui;` を削除する。verify: `cargo build` が通ること

## 2. パネル描画コードの削除

- [ ] 2.1 `src/ui/render.rs` を物理削除する。verify: ファイルが存在しないこと
- [ ] 2.2 `src/ui.rs` の `pub mod render;` と `pub use render::*;` を削除する。verify: `cargo build` が通ること
- [ ] 2.3 `run_panel` / `PanelWriter` / `render_panel` を削除する。verify: `cargo build` が通ること

## 3. app.rs の TUI 関連コード削除

- [ ] 3.1 `run_tui` / `combine_tui_outcomes` を削除する。verify: `cargo build` が通ること
- [ ] 3.2 `use_tui_mode` を削除する。verify: `cargo build` が通ること

## 4. 依存クレートの削除

- [ ] 4.1 `Cargo.toml` から `crossterm` と `ratatui` を削除する。verify: `cargo build` が通ること
- [ ] 4.2 `Cargo.lock` を更新する。verify: `cargo build` が通ること

## 5. テストの削除

- [ ] 5.1 TUI/パネル依存の unit test を削除する。verify: `cargo test` が通ること

## 6. ドキュメント

- [ ] 6.1 README の TUI 関連記述を削除する。verify: README に TUI の記述が残っていないこと

## 7. ゲート

- [ ] 7.1 `cargo fmt --check` exit 0、`cargo build` warning 0、`cargo test` 失敗 0、`openspec validate --all --strict` 全件 pass。verify: 4 コマンドがすべて成功すること
- [ ] 7.2 実端末で no-args 起動し、追記行 ASCII 表示になることを確認する。verify: ユーザーが「問題なし」と確認すること

## Workflow follow-up

- verify → sync → archive → commit の順で締める。
- push は明示的な指示があるまで行わない。
