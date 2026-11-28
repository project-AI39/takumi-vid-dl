# Tasks

前提: `internal-signature-cleanup` が archive 済みで、unit 94 / integration 2、spec 5件、active change 0 を基準とする。この change 後は integration test が0件（unit 94）になる。振る舞い・出力・残すテスト内容は不変であること。

## 1. モジュール root とテストの配置を移動する

- [x] 1.1 `src/startup/mod.rs` を `src/startup.rs` へ `git mv` し、`pub mod context;` 等と `#[cfg(test)] mod tests;` が解決することを確認する。verify: `cargo build` が通ること
- [x] 1.2 `src/ui/mod.rs` を `src/ui.rs` へ `git mv` し、`pub mod render;` と `#[cfg(test)] mod tests;` が解決することを確認する。verify: `cargo build` が通ること
- [x] 1.3 `cli/tests.rs` の `mod video_tests` を `src/video/tests.rs` へ移動し、`video.rs` に `#[cfg(test)] mod tests;` を追加する。verify: テスト内容を変えずに `cargo test` が通ること
- [x] 1.4 `tests/bootstrap.rs` を削除する。verify: 文字列アサーションと関数ポインタ参照の2件が消え、`cargo test` が unit 94件で pass すること
- [x] 1.5 移動後に `use crate::...` のパス修正が不要であることを確認する。verify: `cargo build` が通り、`src/` に旧パスへの参照が残っていないこと
- [x] 1.6 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` / 6561 オラクルが pass すること — PASS（unit 94 / integration 0 / fmt 0 / warning 0 / 6561 pass / 旧パス参照 0）

## 2. 構成監査と最終受入

- [x] 2.1 `src/` 配下に `mod.rs` と `#[path]` が0件であること、モジュール root が `lib.rs` の宣言と一致し、video のテストが `video/tests.rs` にあり、`tests/` にファイルが無いことを確認する。verify: `Get-ChildItem` と `Select-String` で0件を確認し、`lib.rs` の8モジュールがすべて解決されること
- [x] 2.2 全ゲートを通し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 94件 pass / 6561 pass / 非TTY の ANSI・bareCR なし / 引数なし起動の比較行一致 / 実 TTY の表示がユーザー確認で従来どおり / `openspec validate --all --strict` pass（5 spec + 1 change） — PASS（unit 94 / integration 0 / fmt 0 / warning 0 / 6561 pass / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認 / validate 6件 / mod.rs 0 / #[path] 0）
