# Proposal

前提: `event-driven-progress` の S5.5 が PASS 済みであること。unit の基準は 76 / integration 2。

## Why

bootstrap が UI の起動と状態公開を自分で行っているため、ここにダウンロードフェーズを継ぎ足すと `main` と `bootstrap` が神関数化する。段階実行エンジンとアプリ境界を先に用意し、将来のダウンロードを独立したフェーズとして載せられる状態にする。

## What Changes

- `run_stage` を汎用の `run_phase<P: PhaseRunner>` へ昇格させ、fail-fast・未実行段階の halt・公開順を全フェーズ共通の1実装へ集約する
- `app.rs` を新設し、イベントチャネル・UI task・フェーズ順の所有を bootstrap から移動する
- `cli.rs` を新設し、入力解析の境界を用意する（URL と yt-dlp 引数の解釈はまだ実装しない）
- `main.rs` は `app::run()` を呼ぶだけにする
- `download.rs` に `DownloadRequest` / `DownloadStep` / `DownloadContext` の骨格を追加する。プロセス起動は行わず、URL が無い限り phase2 は実行しない
- `tests/bootstrap.rs` の `bootstrap::run()` 文字列検査と参照を `app::run()` へ更新する

## Capabilities

### New Capabilities

（なし。ダウンロードの外部契約は別 change で定義する）

### Modified Capabilities

（なし。引数なし起動の挙動は不変のため `.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 新規: `src/app.rs`、`src/cli.rs`、`src/download.rs`
- 変更: `src/main.rs`、`src/bootstrap.rs`、`tests/bootstrap.rs`
- 引数なし起動・表示・終了コードは不変。ダウンロードの実処理は含まない
