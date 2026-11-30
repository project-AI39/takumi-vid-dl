# Tasks

## 1. app::run の TUI 分岐を無効化

- [ ] 1.1 `use_tui_mode` を常に `false` を返すようにする。verify: no-args TTY でも TUI が起動しないこと
- [ ] 1.2 `run_tui` 呼び出しをコメントアウトする。verify: `cargo build` が通ること

## 2. TUI モジュールのコメントアウト

- [ ] 2.1 `src/ui.rs` の `pub mod tui;` をコメントアウトする。verify: `cargo build` が通ること
- [ ] 2.2 `src/ui/tui.rs` および配下ファイルをコメントアウトする。verify: `cargo build` が通ること
- [ ] 2.3 TUI 依存の `ui::tui::...` 参照をすべてコメントアウトする。verify: `cargo build` が通ること

## 3. テストの無効化

- [ ] 3.1 `src/ui/tui/tests.rs` およびサブテストをコメントアウトする。verify: `cargo test` が通ること
- [ ] 3.2 `src/ui/tests.rs` の TUI/パネル依存テストをコメントアウトする。verify: `cargo test` が通ること

## 4. ドキュメント

- [ ] 4.1 README のフル画面 TUI 説明を「無効化済み」に更新する。verify: README に TUI の起動手順が残っていないこと

## 5. ゲート

- [ ] 5.1 `cargo fmt --check` exit 0、`cargo build` warning 0、`cargo test` 失敗 0、`openspec validate --all --strict` 全件 pass。verify: 4 コマンドがすべて成功すること
- [ ] 5.2 実端末で no-args 起動し、追記行 ASCII 表示になることを確認する。verify: ユーザーが「問題なし」と確認すること

## Workflow follow-up

- verify → sync → archive → commit の順で締める。
- push は明示的な指示があるまで行わない。
