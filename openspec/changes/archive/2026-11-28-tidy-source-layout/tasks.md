# Tasks

前提: 直前の3 change が archive 済みで、unit 76 / integration 2 が基準。各ゲートで `cargo run --quiet` の platform / runtime directory 行が基準と一致することを確認する（バージョン行は日次チェック依存のため比較対象外）。

## 1. S1 module root と core レイヤ（IO ゼロ）

- [x] 1.1 `src/core.rs` と `src/infra.rs` を作成し、各々 `pub mod ...;` と `#[cfg(test)] mod tests;` を宣言する。`lib.rs` に `pub mod core; pub mod infra;` を追加する。旧名への alias は作らない。verify: `cargo build` が通り、`src/core/` と `src/infra/` 配下のモジュールが解決される
- [x] 1.2 `integrity.rs` を `core/verify.rs` へ改名する。`runtime.rs` の `compare_components` もここへ移し、呼び出しを `verify::compare_components` に更新し、全 `use crate::integrity` を `crate::core::verify` へ書き換える。verify: `cargo build` が warning 0、`rg 'crate::integrity' src` と `rg 'runtime::compare_components' src` が 0 件
- [x] 1.3 `platform.rs` と `workspace.rs` の `RuntimePaths` を `core/layout.rs` へ統合し、全 `use crate::platform` を `crate::core::layout` へ書き換える。verify: `cargo build` が通り、`rg 'crate::platform' src` が 0 件で asset 名と全プラットフォームのパス生成 test が動く
- [x] 1.4 `state.rs` を分割する。`Component` / `State` / `needs_check` / `mark_*` は `core/state.rs` へ、`load` / `save` は `infra/workspace.rs` へ（`workspace.rs` の `discover` もここへ移す）。全 `use crate::state` を `crate::core::state`、`use crate::workspace` を `crate::infra::workspace` へ書き換える。verify: `cargo test` が unit 76 / integration 2 のまま通り、`rg 'crate::state|crate::workspace' src` が 0 件
- [x] 1.5 `versions.rs` を分割する。`Tool` / `VersionLine` / `tool_paths` / `first_line` は `core/versions.rs` へ、`run_version` / `process_output` / `check_all` は `infra/process.rs` へ。全 `use crate::versions` を `crate::core::versions` または `crate::infra::process` へ書き換える。verify: `cargo test` が通り、`rg 'crate::versions' src` が 0 件
- [x] 1.6 `progress.rs` を `core/progress.rs` / `core/events.rs` / `core/result.rs` へ分割し、`core/progress.rs` から split 先の型（`ResultKey` / `ResultRow` / `ResultData` / `ProgressEvent` / `EventShape` / `EventSink` / `Phase` / `StepRef` / `Completion`）を `pub use` して子モジュールの `use super::*` を維持し、全 `use crate::progress` を `crate::core::progress` へ書き換える（split 型は progress からの再エクスポート経由で参照）。verify: `cargo test` が通り、`rg 'crate::progress' src` が 0 件
- [x] 1.7 S1 ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check`, `cargo build`, `cargo test`, `cargo run --quiet`
  - 期待: fmt 0 / warning 0 / 76+2 / 比較行一致
  - Pure 性: `rg 'std::fs|tokio::fs|Command::new' src/core`（テスト行を除く）が 0 件
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 判定: FAIL なら S1 の commit を revert — PASS（fmt 0 / warning 0 / 76+2 / 比較行一致 / core IO は test 内のみ / 一時残り 0、commit 9f6fc29）

## 2. S2 infra レイヤ

- [x] 2.1 `net.rs` を `infra/http.rs` へ移動し、全 `use crate::net` を `crate::infra::http` へ書き換える。verify: `cargo build` が通り、`rg 'crate::net' src` が 0 件
- [x] 2.2 `runtime.rs` と `ytdlp.rs` の `Release` / `Asset` / fetch を `infra/github.rs` へ統合する。verify: `cargo test` が通り、`rg 'pub struct (Release|Asset|ReleaseAsset)' src` が `infra/github.rs` の1ファイルだけ
- [x] 2.3 `archive.rs` を `infra/install.rs` へ移動し、全 `use crate::archive` を `crate::infra::install` へ書き換える。verify: `cargo test` が通り、`rg 'crate::archive' src` が 0 件
- [x] 2.4 S2 ゲートを実行し、結果を task 行へ追記する。verify: fmt 0 / warning 0 / 76+2 / 比較行一致 / `core/` の IO 0 件 / 旧パス残存 0 — PASS（commit 2b12146、DTO は infra/github.rs の1箇所のみ）

## 3. S3 startup レイヤ

- [x] 3.1 `src/startup/` を作成し `bootstrap.rs` を `mod.rs` / `context.rs` / `stages.rs` へ分割、`startup/mod.rs` に `pub use context::{BootstrapContext, BootstrapPlan};` と `#[cfg(test)] mod tests;` を置く。`lib.rs` に `pub mod startup;` を追加し、全 `use crate::bootstrap` を `crate::startup` へ書き換える。verify: `cargo build` が warning 0、`rg 'crate::bootstrap' src` が 0 件
- [x] 3.2 `runtime.rs` を `startup/runtime.rs`、`ytdlp.rs` を `startup/ytdlp.rs` へ移動し、`infra/github.rs` と `verify::compare_components` を利用するよう更新し、全 `use crate::runtime` / `crate::ytdlp` を `crate::startup::runtime` / `crate::startup::ytdlp` へ書き換える。verify: `cargo test` が通り、`rg 'crate::runtime|crate::ytdlp' src` が 0 件
- [x] 3.3 `remove_dir` / `remove_file` を `startup/mod.rs` の cleanup と同居させ、cleanup 実装を1箇所にする。verify: `cargo test` が通る
- [x] 3.4 S3 ゲートを実行し、結果を task 行へ追記する。verify: fmt 0 / warning 0 / 76+2 / 比較行一致 / 旧パス残存 0 — PASS（commit af47306、PhaseRunner impl は bootstrap と download の2つ）

## 4. S4 ui レイヤ

- [x] 4.1 `src/ui/` を作成し、現在の `ui.rs` を `ui/mod.rs`（ループ + `PanelWriter` + ANSI + `#[cfg(test)] mod tests;`）と `ui/render.rs`（`render_panel` + 行ビルダー + buffer 描画）へ分割し、`ui/mod.rs` に `pub use render::*;` を置く。`lib.rs` の `pub mod ui;` はそのままで、`crate::ui::*` の参照は不変。verify: `cargo build` が warning 0 で成功
- [x] 4.2 S4 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` / `cargo run --quiet` が通り、fmt 0 / warning 0 / 76+2 / 比較行一致 / 非TTY の ANSI・bareCR なし / TTY 表示がユーザー確認で従来どおり — PASS（commit b432fd9）

## 5. S5 video 改名・テスト集約・最終受入

- [x] 5.1 `download.rs` を `video.rs` へ改名し、`app.rs` / `lib.rs` の参照を更新し、全 `use crate::download` を `crate::video` へ書き換える。`cli.rs` に `#[cfg(test)] mod tests;` を追加し `src/cli/tests.rs` を用意する。verify: `cargo build` が通り、`rg 'crate::download' src` が 0 件
- [x] 5.2 既存の3テストファイルと13のインライン tests を、対応するレイヤの `tests.rs`（`core/tests.rs` / `infra/tests.rs` / `startup/tests.rs` / `ui/tests.rs` / `cli/tests.rs`）へ移す。`src/bootstrap/` / `src/ui/` / `src/progress/` の旧 tests ディレクトリを削除する。verify: `cargo test` が unit 76 / integration 2 のまま通り、`rg 'src/tests/' src` と `rg '#\[path' src` が 0 件
- [x] 5.3 S5.5 最終ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check`, `cargo build`, `cargo test`, `cargo run --quiet`, `openspec validate --all --strict`
  - 期待: fmt 0 / warning 0 / 76+2 / 比較行一致 / spec 7 件 valid
  - 構造: `src/` 直下の .rs が8ファイル以下（main / lib / app / cli / phase / video / core.rs / infra.rs）、旧モジュール名への alias が0件、`core/` に IO が0件、テストが5つのレイヤ別 `tests.rs` に集約、`#[path]` と `src/tests/` が0件
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `— 76/2 pass, specs valid, commit <hash>`
  - 判定: FAIL なら S5 の commit を revert — PASS（commit 60f5a05、76+2 / core production IO 0 / `#[path]` 0 / 5 test files）

## Workflow follow-up

- レビュー満足後に change を archive する
- 挙動変更が無いため spec sync は行わず、archive 後に検証して commit する
