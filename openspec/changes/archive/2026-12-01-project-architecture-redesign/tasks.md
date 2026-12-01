# Tasks

## 1. ベースラインと仕様の確定

- [x] 1.1 現状の `cargo run -- --version` 出力を一時ファイルへ保存し、`cargo test` が 110 pass であることを記録する。verify: 保存出力に `--- [ PREFLIGHT ] ---`、`--- [ RUNTIME ] ---`、`RES  | status` がこの順に含まれる
- [x] 1.2 4つの spec delta（cli-foundation / cli-progress-display / video-download / runtime-bootstrap）が design.md の D1〜D7 と対応することを確認する。verify: `openspec validate project-architecture-redesign --strict` が exit 0

## 2. デッドコード削除（振る舞い不変）

- [x] 2.1 `src/app.rs` の TUI コメントブロックと `use_tui_mode` を削除する。verify: `use_tui_mode|run_tui|combine_tui_outcomes` の検索が 0 件、`cargo build` が warning 0
- [x] 2.2 `infra/process.rs::split_lines` とそのテストを削除し、行分割を `emit_lines` に一本化する。verify: `cargo test infra::tests::process_tests` が pass、`split_lines` の参照が 0 件
- [x] 2.3 `ProgressState` のテスト専用 helper（`finish_success` / `finish_error` / `abort_pending` / `resolved` / `skipped` / `failed`）を削除し、`core/tests.rs` と `ui/tests.rs` をイベント適用ベースへ書き換える。verify: `cargo test` が全 pass、`cargo clippy --all-targets` が warning 0
- [x] 2.4 `Stage::label()` / `Stage::description()` に表示用テキストを集約し、`ui::stage_preflight()` のテーブルを廃止する。verify: 1.1 のベースライン出力と段階行が文字単位で同一
- [x] 2.5 `DownloadDisplay.command_lines: Vec<String>` を `command: String` に、`now_string()` の format を `OnceLock` に変更する。verify: `cargo test ui::tests` が pass、出力の `CMD` 行が不変

## 3. core の循環解消とイベント縮小

- [x] 3.1 `src/core/model.rs` を新設して `Stage` / `StageStatus` / `Outcome` を移動し、`events.rs` と `progress.rs` の参照先を変更する。verify: `core/events.rs` が `core::progress` を参照しない、`cargo build` が exit 0
- [x] 3.2 `impl EventSink for watch::Sender<ProgressState>` を `app.rs` へ移動する。verify: `src/core/` 内に `tokio::sync` の参照が 0 件、`cargo build` が warning 0
- [x] 3.3 `ProgressEvent` から `Phase` / `PhaseStarted` / `PhaseCompleted` / `StepRef` / `EventShape` を削除し、`StepStarted` / `StepCompleted` の `step` を `Stage` に統一して `phase.rs` と `startup.rs` を更新する。verify: `cargo build` が exit 0、`EventShape` の参照がテスト外に 0 件
- [x] 3.4 `startup/tests.rs` の期待イベント列をテスト専用の比較ヘルパーへ機械変換する（decode/encode と 3^8 ケース定義は変更しない）。verify: `cargo test startup::tests` が全 pass（6561 ケースを含む）

## 4. download 経路の単純化

- [x] 4.1 `video::execute(&DownloadRequest, &Workspace, &dyn LineSink) -> Result<ExitStatus>` を実装し、`DownloadStep` / `DownloadContext` / `Prepared` の公開範囲と `NoopSink` を削除する。verify: `cargo build` が exit 0、`NoopSink` の参照が 0 件
- [x] 4.2 `app::run_legacy` を `execute()` 経路へ変更し、非ゼロ終了時のエラー文言・`DownloadFinished` ラベル・CLI 終了コードを現状どおりに保つ。verify: 1.1 のベースラインと `RESULT` 行・エラー文言が同一、`cargo test app::tests` が pass
- [x] 4.3 `video/tests.rs` の段階イベントテストを `execute()` の準備失敗／実行結果テストへ書き換え、argv 構築・マスク・不正エンコーディングの既存テストを維持する。verify: `cargo test video::tests` が全 pass、マスク値が `PRIVATE` のまま

## 5. BootstrapContext の分離と前提欠落の失敗化

- [x] 5.1 `BootstrapArtifacts` を新設して `BootstrapContext` を `state` / `workspace` / `client` / `plan` / `artifacts` / `versions` / `now` に縮小する。verify: `cargo build` が exit 0、`cargo test startup::tests` が全 pass
- [x] 5.2 `Stage::execute` の `Skipped` を `plan` 由来のみに限定し、成果物欠落を理由付きの失敗へ変更する。verify: manifest / checksums / archive 欠落と yt-dlp tag 欠落の3テストが追加され pass、更新不要時は `Skipped` のまま
- [x] 5.3 失敗経路でも `cleanup()` が呼ばれ一時成果物が削除されることを確認する。verify: `cleanup_removes_temporary_artifacts` と `cleanup_runs_on_success_and_failure` が pass

## 6. 配置知識の一元化

- [x] 6.1 `RuntimePaths` に segment 定数・`exe_suffix()`・`executable_name()` を追加し、`core/versions.rs` と `core/layout.rs` の `cfg!(windows)` を削除する。verify: `cargo test core::tests::layout_tests` と `core::tests::version_tests` が pass
- [x] 6.2 `infra/install.rs::component_for_path` を相対 `Path` 比較へ書き換え、文字列 `format!` 比較を廃止する。verify: ZIP allow-list と path traversal の既存テストが pass、`cargo clippy --all-targets` が warning 0

## 7. 描画ゴールデンテストとドキュメント

- [x] 7.1 `Output::render` から `write_dashboard(&self, state, started_at, finished_at)` を抽出し、公開 API を維持する。verify: `cargo test ui::tests` が全 pass
- [x] 7.2 固定時刻で完全な出力を比較するゴールデンテストを追加する（引数あり／なし同一、stderr 行混入、download ありの3ケース）。verify: 3ケースが pass、出力が ASCII のみでフッター `=` 80文字で終わる
- [x] 7.3 `README.md` の表示例をゴールデン期待値と同じ文字列へ更新する。verify: `+---`、`READY`、ドットリーダー、`runtime directory` の出現が 0 件、`--- [ PREFLIGHT ] ---` と `RES  | status` が含まれる

## 8. 全体ゲート

- [x] 8.1 `cargo fmt --check` / `cargo build` / `cargo test` / `cargo clippy --all-targets` を実行して結果を記録する。verify: 4つとも exit 0、build/clippy の warning 0、test が全 pass
- [x] 8.2 `openspec validate --all --strict` を実行する。verify: 5 spec すべて pass（更新後の cli-foundation / cli-progress-display / video-download / runtime-bootstrap を含む）
- [x] 8.3 実端末で引数あり（`cargo run -- --version`）と引数なし（`cargo run`）の出力を比較する。verify: 両者の表示が同一で、1.1 のベースラインと順序・書式が一致する

## Workflow follow-up

- 各ステップは原子コミット（日本語の emoji 付き type 形式）で記録する。push は明示的な依頼がある場合のみ行う。
- 全ゲート通過後、4 capability の delta を main spec へ sync する。
- change を検証して archive し、archive コミットを作成する。
- CI 追加、`archive/`・`.webm`・`docs/yt-dlp_README.md` の削除は今回の対象外（design.md の Open Questions を参照）。
