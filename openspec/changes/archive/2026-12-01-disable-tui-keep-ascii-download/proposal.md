# Proposal

## Why

追記行＋ASCII 表記によるダウンロード機能が完成したため、それ以外の表示経路（フル画面 TUI、旧パネル描画）は不要になった。大量のコードを一度に削除すると誤りが混入するリスクがあるため、まずコメントアウトで無効化し、ビルドとテストが通る状態を保つ。

## What Changes

- `app::run` の TUI 分岐を無効化し、常に追記行 ASCII ルートを使うようにする。
- `ui::tui` モジュール全体と関連する描画コードをコメントアウトで無効化する。
- TUI 依存の unit test をコメントアウトし、`cargo test` が通る状態を保つ。
- `Cargo.toml` の依存はそのまま残置する（完全削除は後続 change で行う）。
- `use_tui_mode` は常に `false` を返すようにする。

## Capabilities

### New Capabilities

- なし

### Modified Capabilities

- `tui-wizard`: フル画面 TUI の起動を無効化する。引数なし TTY でも追記行 ASCII 表示を使う。
- `cli-progress-display`: 旧パネル描画コードの無効化を記録する（表示契約自体は変更しない）。

## Impact

- `src/app.rs`: TUI 分岐の無効化。
- `src/ui.rs`: `run` は追記行ルートのみ（既にそう）。
- `src/ui/tui.rs` および配下: コメントアウト。
- `src/ui/tui/tests.rs` および各サブテスト: コメントアウト。
- `src/ui/tests.rs`: TUI/パネル依存のテストをコメントアウト。
- README: フル画面 TUI の説明を「無効化済み」に更新。
