# Proposal

## Why

TUI と旧パネル描画はコメントアウトで無効化済みで、復元の予定もない。依存クレート (ratatui / crossterm) も不要になった。デッドコードを残すとビルド時間と保守コストが増えるため、物理削除する。

## What Changes

- `src/ui/tui/` ディレクトリを物理削除する。
- `src/ui.rs` の `pub mod tui;` を削除する。
- `src/ui.rs` の `run_panel` / `PanelWriter` / `render_panel` 依存コードと `render.rs` を削除する。
- `src/app.rs` の `run_tui` / `combine_tui_outcomes` を削除する。
- `Cargo.toml` から `crossterm` と `ratatui` を削除する。
- 関連する unit test を削除する。

## Capabilities

### New Capabilities

- なし

### Modified Capabilities

- `tui-wizard`: フル画面 TUI capability を廃止する。
- `cli-progress-display`: 旧パネル描画 capability を廃止する。

## Impact

- `src/ui/tui/` 削除
- `src/ui/render.rs` 削除
- `src/ui.rs` から TUI/パネル関連コードを削除
- `src/app.rs` から TUI 関連コードを削除
- `Cargo.toml` / `Cargo.lock` 更新
- README 更新
