# Design

## Context

TUI と旧パネル描画はコメントアウトで無効化済み。復元の予定がないため物理削除する。

## Goals / Non-Goals

**Goals:**

- デッドコードを物理削除する。
- 依存クレートを削除する。
- ビルドとテストが通る状態を維持する。

**Non-Goals:**

- 表示契約の変更。
- 新機能の追加。

## Decisions

### 1. 物理削除

コメントアウトではなくファイルごと削除する。git 履歴から復元可能。

### 2. 依存削除

`Cargo.toml` から `crossterm` と `ratatui` を削除する。`Cargo.lock` は `cargo build` で更新。

### 3. テスト削除

TUI/パネル依存のテストを削除する。`render_panel` / `PanelWriter` のテストも削除。

## Risks / Trade-offs

- 削除範囲が広いため、ビルドエラーが多発する可能性がある。段階的に削除する。
- `ui::run` は追記行ルートのみになる。

## Open Questions

- なし
