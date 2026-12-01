# Proposal

## Why

現在のアーキテクチャは、削除済み TUI / 旧パネルの残骸（`ProgressState.download.logs/issues`、`StateLineSink`、`wrap_text`、`EventShape`）をドメイン層に残したまま、出力先が `ui::run` と `PlainLineSink` の2系統に分かれている。さらに Runtime ラベルが複数箇所に定義され、README の表示例と実装が乖離している。機能そのものは安定しているため、外部から観測できる表示を変えずに、責任範囲とデータ経路を実態に合わせて再設計する。

## What Changes

- 出力境界を単一 writer に統合する。`ui::run` が出力先を所有し、ダウンロード行も同じ writer を経由して出す。
- `DownloadDisplay` を実際に使用される `command_lines` と `result` に縮小し、未使用の `logs` / `issues` / `stderr_lines` と `DownloadLine` / `DownloadIssue` イベントを廃止する。
- 表示専用だった `StateLineSink`、`wrap_text`、`EventShape`、`panel_label()`、`ResultRow::cli_line()` を削除する。
- Runtime 表示ラベルを `ResultKey` に一本化し、`ui.rs` 内のハードコード上書きを廃止する。
- `run_ascii_lines` 内の Runtime 行描画重複を 1 関数へ集約する。
- README の表示例を実装に合わせて更新する。
- 外部から観測できる ASCII 追記行の内容・順序・書式は変更しない。

## Capabilities

### New Capabilities

- なし

### Modified Capabilities

- なし（純粋な内部リファクタリング。`.openspec.yaml` の `skip_specs: true` により spec delta は作成しない）

## Impact

- `src/core/progress.rs`, `src/core/events.rs`, `src/core/result.rs`
- `src/ui.rs`, `src/app.rs`, `src/video.rs`
- `src/infra/process.rs`（`LineSink` の受け取り方）
- 各 `tests.rs`
- `README.md`

対象外: `archive/` の旧 Tauri/React 実装、CI 整備、TUI の復活、表示形式の変更。

完了条件: `cargo fmt --check` exit 0、`cargo build` warning 0、`cargo test` 失敗 0、`cargo clippy --all-targets` warning 0、`openspec validate --all --strict` 全件 pass、実端末で引数あり／なしともに同一の ASCII 表示になること。
