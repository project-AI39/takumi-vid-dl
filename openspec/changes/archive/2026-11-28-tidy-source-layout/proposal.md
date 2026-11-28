# Proposal

## Why

3回のリファクタで論理的な責任境界は整ったが、物理配置は `src/` に17個の .rs がフラットに並んだままである。テストは3モジュールだけ兄弟 `tests.rs` へ分離され、残り13ファイルはインラインのままという中途半端な状態で、ファイル名（`archive.rs` と repo 直下の `archive/`、`net.rs` と `download.rs`）も意味が読み取りづらい。`runtime.rs` と `ytdlp.rs` は GitHub release DTO を重複実装している。

## What Changes

- `src/` を `model/` / `bootstrap/` / `transport/` / `ui/` の4レイヤへ再配置する
- 複数責務を持つ `bootstrap.rs` / `ui.rs` / `progress.rs` を1ファイル1責務へ分割する
- `integrity.rs → verify.rs`、`archive.rs → install.rs`、`net.rs → http.rs` に改名し、`transport/github.rs` で release DTO を統合する
- 全 unit test を `src/tests/` に集約し、本番ファイルからテストを除去する
- `lib.rs` の再エクスポートで `use crate::...` の参照を段階的に移行する
- CLI の挙動・出力・表示は一切変更しない

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。純粋な配置・命名の整理のため `.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 変更: `src/` 配下ほぼ全ファイル、`src/tests/`（新規）、`tests/bootstrap.rs`（必要なら最終段階で見直し）
- 依存: `use crate::...` のパス更新（再エクスポートで段階移行）
- 外部契約: なし。引数なし起動の出力・終了コード・端末表示は不変
