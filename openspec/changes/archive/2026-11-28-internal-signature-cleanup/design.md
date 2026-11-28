# Design

## Context

動機は `proposal.md - Why` を参照。現状 `PhaseRunner::run` は `step / ctx / sink / partial / now` を受け取るが、`run_phase` がイベント発行と部分 Result を管理するため、実装側の `sink` と `partial` は常に未使用である。`now` も bootstrap だけで使う。また download の `Prepare` が3つの `Option` を個別に埋め、`Execute` がそれぞれ `None` を検査している。

## Goals / Non-Goals

**Goals:**

- trait の引数を実際に使うものだけに絞る
- download の準備状態を1つの値へ集約し、不正な状態を型で排除する
- 外部挙動を一切変えずに上記を達成する

**Non-Goals:**

- `impl Future` から `async fn` への変更（clippy のスタイル提案で、この change の対象外）
- イベント列や `ProgressState` の変更
- エラー出力の所有権（別件・spec 判断が必要）

## Decisions

### 1. `PhaseRunner::run` を `run(&self, step, ctx)` にする

`sink` と `partial` を trait から削除する。両者は既に `run_phase` が持っており、実装側へ渡す理由がない。

- 代替案 A: 将来のために残す → 却下。未使用引数は誤った責務配置を誘発し、YAGNI に反するため。
- 代替案 B: `run_phase` も `partial` を廃して `ResultData` を context に移す → 却下。部分 Result の取得は bootstrap 固有で、共通化すると結合が増えるため。

### 2. `now` は `BootstrapContext` のフィールドへ移す

`BootstrapPlan` の計算にも同じ時刻を使っているため、`BootstrapContext::new` で受け取って保持する。download は時刻を必要としないので context に持たない。

- 代替案 A: trait に `now` を残す → 却下。download 実装で未使用の引数が残り、今回の見直しの趣旨が半減するため。
- 代替案 B: 両 context に `now` を入れる → 却下。download には不要な状態を増やすだけのため。

### 3. `DownloadContext` は `Option<Prepared>` だけを持つ

`Prepared { argv, path, path_env }` を定義し、`Prepare` が `Some` を設定、`Execute` が `take()` で消費する。3つが同時に揃うことを型で保証し、個別の `None` 検査を消す。

- 代替案 A: 3つの `Option` に検証メソッドを追加する → 却下。不正な組み合わせが依然として表現できてしまうため。
- 代替案 B: `Pending` / `Prepared` の enum 状態機械を導入する → 却下。`Option` で十分で、追加の型・遷移ルールは過剰なため。

### 4. 挙動不変の確認

`run_phase` のイベント発行順・fail-fast・halt・部分 Result は一切変更しない。6561 パターンのオラクルと出力比較で回帰を止める。

## Risks / Trade-offs

- [テスト用 runner のシグネチャ更新漏れ] → `startup/tests.rs` と `cli/tests.rs` の両方を新しい trait に合わせ、`cargo test` で検出する
- [`now` の二重管理] → `BootstrapPlan::compute` と context 保持で同じ値を使い、時刻の取り直しは行わない
- [`Prepared` の可視性] → テストから検証しやすいよう `pub` にするが、外部 crate への契約は変えない

## Migration Plan

1. S1: trait と `run_phase`、両実装と呼び出し元、テスト用 runner を更新する
2. S2: `Prepared` を導入し、Prepare / Execute のデータ受け渡しを差し替える
3. S3: 最終ゲート（fmt / build / test / 6561 / 非TTY / TTY）

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。
