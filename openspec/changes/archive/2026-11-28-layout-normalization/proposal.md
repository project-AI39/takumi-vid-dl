# Proposal

前提: `internal-signature-cleanup` が archive 済みで、spec 5件 / 32 requirements、unit 94 / integration 2 を基準とする。振る舞いは一切変えない。

## Why

`src/` では `core.rs` / `infra.rs` / `cli.rs` が「root file + ディレクトリ」方式なのに、`startup/mod.rs` と `ui/mod.rs` は「ディレクトリ内 mod.rs」方式で、モジュール root の書き方が2種類混在している。また `video.rs` は実機能を持つにもかかわらず、そのテストが `cli/tests.rs` の `mod video_tests` に置かれたままになっている。さらに `tests/bootstrap.rs` の2件は `main.rs` のソース文字列検査と関数ポインタ参照だけで、挙動をテストしていない。`#[path]` 属性や依存の循環は無いが、配置の判断コストと「機能とテストが離れる」不整合が残る。置き場所だけを揃えれば、これらは解消できる。

## What Changes

- `src/startup/mod.rs` を `src/startup.rs` へ移動する
- `src/ui/mod.rs` を `src/ui.rs` へ移動する
- 移動後も `pub mod context;` / `pub mod render;` / `#[cfg(test)] mod tests;` などの宣言はそのまま有効で、`use crate::...` のパスも変わらない
- `core.rs` / `infra.rs` / `cli.rs` の root file 方式は維持する
- `cli/tests.rs` の `mod video_tests` を `src/video/tests.rs` へ移動し、`video.rs` に `#[cfg(test)] mod tests;` を追加する。`cli/tests.rs` は入力境界のテストだけを持つ
- それ以外のレイヤ別 `tests.rs`（`core` / `infra` / `startup` / `ui`）は維持する
- `tests/bootstrap.rs` を削除する。2件は挙動テストではなく、`main.rs` の文字列検査とコンパイル時の存在確認にすぎず、後者は `main.rs` の呼び出しで既に保証されている

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。ファイルの置き場所のみで外部挙動・spec は不変のため、`.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 移動: `src/startup/mod.rs` → `src/startup.rs`、`src/ui/mod.rs` → `src/ui.rs`、`cli/tests.rs` の video テスト → `src/video/tests.rs`
- 削除: `tests/bootstrap.rs`（integration test 2件）
- 変更: `video.rs` に `#[cfg(test)] mod tests;` を1行追加するのみ。それ以外の宣言と参照は動的解決のため修正不要
- 検証: `cargo build` / `cargo test` / 6561 オラクル / 非TTY 出力比較 / 実 TTY 表示
- `src/` 配下のモジュール root は root file 方式に統一され、`mod.rs` は0件になる
- src 内のテストファイルは5→6になるが、機能とテストが対応する配置になる。integration test は2→0になる
