# Design

## Context

動機は `proposal.md - Why` を参照。現状 `core.rs` / `infra.rs` / `cli.rs` は root file + ディレクトリ、`startup/mod.rs` / `ui/mod.rs` はディレクトリ内 mod.rs で、同一リポジトリに2つの方式が混在している。さらに `video.rs` は実機能を持つが、テストは `cli/tests.rs` の `mod video_tests` に置かれたままである。`tests/bootstrap.rs` の2件は `main.rs` のソース文字列検査と関数ポインタ参照だけで挙動を保証していない。`#[path]` 属性や循環依存は無い。`tidy-source-layout` で決めたレイヤ別 tests.rs は、video のテストだけを功能和わせて配置し直す。

## Goals / Non-Goals

**Goals:**

- モジュール root を1つの方式へ統一する
- ファイルの移動と削除だけで完結させ、実装コード・参照・残すテスト内容を変えない

**Non-Goals:**

- `core` / `infra` / `startup` / `ui` のレイヤ別 tests.rs の再分割（前の change の決定を維持する）
- `features/` のような新しい階層の追加
- CI / README / エラー出力の所有権の変更

## Decisions

### 1. root file + ディレクトリ方式へ統一する

`src/startup/mod.rs` を `src/startup.rs` へ、`src/ui/mod.rs` を `src/ui.rs` へ移動する。`mod core;` / `mod startup;` のような宣言はそのまま解決され、`pub mod render;` と `#[cfg(test)] mod tests;` も同じディレクトリ内のファイルを指す。

- 代替案 B: `core.rs` / `infra.rs` / `cli.rs` を `mod.rs` 側へ寄せる → 却下。root file が3つ増え、Rust 2018 の慣例から遠ざかるため。
- 代替案 C: `features/` 階層を追加する → 却下。階層が増えるだけで、現在の規模では利点が薄いため（YAGNI）。

### 2. 互換 alias や `#[path]` は作らない

移動後に旧パスへの alias を残さず、標準のモジュール解決だけを使う。以前の `tidy-source-layout` と同じ方針。

- 代替案: `#[path = "ui/mod.rs"]` で互換を保つ → 却下。混在が解消されず、将来の混乱の元になるため。

### 3. レイヤ別 tests.rs は維持する（video は例外）

`core` / `infra` / `startup` / `ui` / `cli` の5ファイル構成は維持する。`startup/tests.rs` が877行だが、これは6561 パターンのオラクルが理由で、分割しても総行数是変わらずモジュール配線だけが増える。

- 代替案 D: すべてをモジュール別へ再分割する → 却下。前の change の決定を取り消すだけのため。

### 4. video のテストを機能の隣へ置く

`cli/tests.rs` の `mod video_tests` を `src/video/tests.rs` へ移動し、`video.rs` に `#[cfg(test)] mod tests;` を追加する。`tidy-source-layout` の決断は `video` が骨格だった頃のもので、今は実機能を持つため、入力境界のテストとダウンロードのテストを分ける方が責務が明確になる。テスト内容は一切変更しない。

- 代替案: `cli/tests.rs` に残す → 却下。機能とテストが離れ、cli がダウンロードの知識を持ち続けるため。

### 5. 挙動をテストしていない integration test を削除する

`tests/bootstrap.rs` の2件を削除する。1件目は `include_str!("../src/main.rs")` による文字列検査で、実装の書式に依存するだけである。2件目は `app::run` の関数ポインタ参照で、`main.rs` が実際に呼び出している時点でコンパイルが保証するため重複している。unit test は挙動を直接検証しており、integration suite が空になってもカバレッジは失われない。

- 代替案 A: 公開 API を叩く integration test へ書き換える → 却下。unit test と重複し、新たな保証が増えないため。
- 代替案 B: src 側へ移動する → 却下。文字列アサーションの価値は移動しても変わらないため。

### 6. 挙動不変の確認

移動前後で `cargo test`、6561 オラクル、非TTY 出力、実 TTY 表示を比較する。spec は変更しない。integration test の基準は2→0件へ更新する。

## Risks / Trade-offs

- [移動漏れで `mod tests;` が解決されない] → `cargo test` で検出し、該当ファイルを正しいディレクトリへ置き直す
- [`use crate::...` のパスが壊れる] → モジュール名は変わらないため影響しない。コンパイルで確認する
- [git が rename を検出しない] → `git mv` を使い、`git status` で移動として表示されることを確認する
- [video テスト移動で参照が切れる] → `cli/tests.rs` から `mod video_tests` を丸ごと移し、`cargo test` で全テストが動くことを確認する
- [integration test 削除で回帰を見逃す] → 2件はいずれも挙動を検証していないため、`cargo test` の unit 94件と 6561 オラクルで必要な保証は残る

## Migration Plan

1. S1: 2つの mod.rs と video テストを `git mv` で移動し、`tests/bootstrap.rs` を削除してビルドとテストを通す
2. S2: 構成監査（`mod.rs` 0件、`#[path]` 0件、モジュール一覧一致）と最終ゲート

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。
