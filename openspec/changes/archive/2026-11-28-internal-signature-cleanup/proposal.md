# Proposal

前提: `output-boundary-cleanup` が archive 済みで、spec 5件 / 32 requirements、unit 94 / integration 2 を基準とする。意図する振る舞いは変えない。

## Why

`PhaseRunner::run` は5つの引数を持つが、`sink` と `partial` は bootstrap と download の両実装で未使用、`now` は download では未使用である。イベント発行は既に `run_phase` が担っており、trait に残された引数は誤った責務配置を誘発する。また `DownloadContext` が `argv` / `ytdlp_path` / `path_env` を別々の `Option` で保持するため、「Execute は Prepare の後だけ」という不変条件を型で表せず、個別の `None` 検査が必要になっている。

## What Changes

- `PhaseRunner::run` から `sink` と `partial` を削除する
- `now` は `BootstrapContext` のフィールドへ移し、trait は `run(&self, step, ctx)` のみにする
- `run_phase` は引き続き開始・確定・fail-fast・halt・部分 Result の発行を担う
- `DownloadContext` の3つの `Option` を `Option<Prepared>` 1つへ集約し、Prepare が `Some` を、Execute がそれを消費する形にする
- テスト用 runner と呼び出し元を新しいシグネチャへ更新する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。公開挙動・出力・終了コードは変えないため、`.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 変更: `src/phase.rs`、`src/startup/context.rs`、`src/startup/mod.rs`、`src/startup/stages.rs`、`src/startup/tests.rs`、`src/video.rs`、`src/app.rs`、`src/cli/tests.rs`
- 検証: 6561 パターンのイベント列オラクル、94+2 の unit / integration、非TTY 出力比較
- 外部挙動: 不変
