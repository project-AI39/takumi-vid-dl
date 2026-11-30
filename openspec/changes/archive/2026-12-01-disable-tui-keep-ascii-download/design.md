# Design

## Context

追記行 ASCII 表示が完成し、フル画面 TUI と旧パネル描画は不要になった。削除ではなくコメントアウトで無効化し、後から復元可能な状態を保つ。

## Goals / Non-Goals

**Goals:**

- TUI を起動しない状態にする。
- コメントアウトでコードを残し、復元可能にする。
- `cargo build` / `cargo test` が通る状態を維持する。

**Non-Goals:**

- コードの物理削除。
- 依存クレートの削除。
- 表示契約の変更。

## Decisions

### 1. app::run の TUI 分岐を無効化

`use_tui_mode` を常に `false` を返すようにし、`run_tui` 呼び出しをコメントアウトする。`run_legacy` だけを使う。

### 2. TUI モジュールをコメントアウト

`src/ui/tui.rs` と配下ファイルを `/* ... */` または `#[cfg(false)]` で無効化する。`pub mod tui;` をコメントアウトする。

### 3. テストの無効化

TUI/パネル依存のテストをコメントアウトする。`cargo test` が通ることを確認する。

## Risks / Trade-offs

- コメントアウトの範囲が大きいため、ビルドエラーが出る可能性がある。段階的にコメントアウトする。
- 将来の復元時にコメント解除が必要。

## Open Questions

- なし
