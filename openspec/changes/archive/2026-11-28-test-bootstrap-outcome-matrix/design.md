# Design

## Context

`bootstrap::run()` は UI task と worker task を起動し、worker の `orchestrate()` が `Stage::ALL` の8段階を順に実行する。各段階は `Stage::execute()` が実際の I/O（ネットワーク・ZIP 展開・プロセス起動）を行い、`run_stage()` が `Outcome` を `StageStatus` へ変換して `watch` に公開する。失敗時は `run_stage()` が `abort_pending()` と `finish_error()` を行い、`orchestrate()` の `?` がループを打ち切る。

現状は失敗ケースが1通りしかテストされておらず、`orchestrate()` が `Stage::execute()` を直呼びするため、任意の段階結果を注入してループ全体を回す手段がない。rustc 1.100 なので RPITIT（trait メソッドの `impl Future`）が使える。

## Goals / Non-Goals

**Goals:**

- 8段階すべてについて、成功・失敗・スキップの任意の組合せを注入して状態遷移を検証する
- 3^8 = 6561 通りを、実 I/O なしで決定的に実行する
- 本番のオーケストレーションをそのまま通し、fail-fast の打ち切りまで検証する
- 失敗ケースを特定できる診断情報付きのテストにする

**Non-Goals:**

- 本番の bootstrap 挙動、CLI 表示、state 形式の変更
- 新しい依存クレートの導入
- 実ネットワークや実バイナリを使った結合テストの追加
- `Stage::execute()` 各段階の内部ロジック（checksum 検証や展開など）のテスト拡充

## Decisions

### 1. 注入口は `StageRunner` trait + `orchestrate_with`

```rust
trait StageRunner {
    fn run<'a>(&'a self, stage: Stage, plan: &'a BootstrapPlan,
               ctx: &'a mut BootstrapContext, now: OffsetDateTime)
        -> impl Future<Output = Result<Outcome>> + 'a;
}
```

- 本番: `RealRunner` が `Stage::execute(stage, plan, ctx, now)` へ委譲する
- テスト: `ScriptedRunner` が注入された結果を即座に返す
- `orchestrate_with(tx, preflight, state, client, runner)` を追加し、既存 `orchestrate()` は `RealRunner` を渡す薄いラッパーにする

** alternatives:**

- `Fn(...) -> Pin<Box<dyn Future>>` を引数にする方法は HRTB とライフタイム境界が複雑になるため却下
- テスト専用の「ループを模した純関数」を作る方法は、本番の `?` による打ち切りと drift するリスクがあるため却下

### 2. HTTP client を引数に出す

`orchestrate()` 内で `http::client()` を生成していた箇所を `orchestrate_with()` の引数へ移す。本番は従来どおり1個生成して渡し、テストは1個を全ケースで共有する。6561回の Client 生成を避け、接続は張られない。

### 3. `ScriptedRunner` は結果だけを返す

- スクリプトは `Fn(Stage) -> Result<Outcome>` とする。`anyhow::Error` は Clone 不可のため、呼び出しごとに fresh に生成する
- 呼び出された段階を `RefCell<Vec<Stage>>` に記録し、fail-fast の「以降が実行されない」を検証可能にする
- `Preflight` と `State` は Clone 可能なため、テスト前に1個ずつ作り、各ケースへ clone して渡す。`preflight::check()` はディレクトリを作るのでケースごとには呼ばない

### 4. 24 の可読ケース

`Stage::ALL` の各段階 × `Outcome` 3通りについて、期待ステータス・呼び出し順・`resolved()`・`skipped()`・`finished`・`error`・Result 行を手で記述したテストを追加する。オラクル自体の妥当性を人間に読める形で担保し、境界ケース（先頭 failing・末尾 failing）を明示する。

### 5. 6561 の網羅ループ

- `#[tokio::test]` を1個だけ作り、その中で `for code in 0..3u32.pow(8)` を回す。6561個の test 関数は作らない（コンパイル時間とバイナリ肥大を避ける）
- `code` を3進数8桁にデコードし、各桁を `Done` / `Skipped` / `Err` に対応付ける
- ケースごとに `watch` channel と `ScriptedRunner` を作り、`orchestrate_with()` を await して最終状態を読む
- アサーション文言に `code` とデコード結果を含める

### 6. 期待値は入力の桁から直接計算する

`ProgressState::resolved()` などの本番集計メソッドを期待値に使わない。独立したオラクルを以下のように計算する。

```
first_err = 最初に Err の位置 k（なければ None）
status[i] = i < k ? (Done=>Success / Skipped=>Skipped)
          : i == k ? Failed
          : Aborted
calls     = 0..k（Err なしなら 0..8）
resolved  = Err あり => k / なし => 8
skipped   = 実行した範囲の Skipped 数
finished  = 常に true
error     = Err がある場合のみ Some
result    = 先頭2行が platform / runtime directory
```

`Instant::now()` と `OffsetDateTime::now_utc()` は `elapsed` にしか影響しないため、経過時間は厳密比較しない。

## Risks / Trade-offs

- **[オラクルの誤り]** → 手で期待値を書いた24ケースと先頭・末尾の境界ケースでオラクルを念押しする。オラクルは本番の集計メソッドを使わない
- **[本番コードの複雑化]** → trait と generic を1つ足すだけに留め、`RealRunner` は委譲のみの薄い実装にする。挙動変更は行わない
- **[6561入力が511状態に潰れる]** → fail-fast により最初の失敗以降の入力は観測されないが、全入力に対して壊れないことを証明する網羅として意味がある。設計内で明示する
- **[テスト時間]** → 純粋な状態遷移と `watch` の送受信のみで外部 I/O はない。実行時間を実測し、遅い場合はケース分割や共有範囲を見直す
- **[一時ディレクトリの残置]** → テスト用 preflight のルートは1個だけ作り、テスト終了時に削除する
- **[失敗時の診断]** → アサーションにケース番号を入れ、どの組合せで壊れたか即座に分かるようにする

## Migration Plan

ランタイムの移行は不要。実装後に `cargo fmt --check` / `cargo build` / `cargo test` を実行し、既存テストが壊れていないことを確認する。新規テストの実行時間を記録する。

## Open Questions

なし
