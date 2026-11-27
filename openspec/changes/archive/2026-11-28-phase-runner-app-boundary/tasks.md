# Tasks

前提: `event-driven-progress` の S5.5 が PASS 済みであること。unit の基準は 76 / integration 2。

## 1. S6 run_phase 汎化と app 境界

- [x] 1.1 `PhaseRunner` trait（関連型 `Step` / `Context` と `async fn run`）と汎用 `run_phase` を追加し、`run_stage` を置換する。verify: `cargo build` が Rust 1.100 で成功し、24 件・6561 件が `run_phase` 経由で pass — src/phase.rs を新設、bootstrap/scripted 両 runner が PhaseRunner を実装、75/2
- [x] 1.2 `app.rs` を新設し、イベントチャネル・UI task・フェーズ順の所有を `bootstrap.rs` から移動する。verify: `cargo test` が通り、`bootstrap.rs` に UI spawn が無いこと — bootstrap は sink への emit のみ、app が channel/UI/フェーズ順を所有
- [x] 1.3 `cli.rs` に `Args` と no-arg 検証だけを追加する。verify: `cargo build` が通り、URL / yt-dlp 引数の解釈コードが無いこと — Args::parse が余分な引数を拒否するのみ、解釈ロジックなし
- [x] 1.4 `main.rs` を `app::run()` 呼び出しだけにし、`tests/bootstrap.rs` の文字列検査と参照を `app::run()` へ更新する。verify: integration test が 2 件 pass し、`main.rs` が 8 行以下 — main 6行、integration 2件 pass
- [x] 1.5 S6.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check`, `cargo build`, `cargo test`, `cargo run --quiet`, 実 TTY 起動
  - 期待: S5.5 と比較して platform / runtime directory 行が完全一致（バージョン行はネットワーク依存のため比較対象外）、unit 76 / integration 2
  - 段階実装: `rg 'impl PhaseRunner' src` が **bootstrap の1つ**。`download.rs` は S7 で作るため、ここではまだ存在しない
  - 必須確認: `tests/bootstrap.rs` が `bootstrap::run()` を参照していない
  - TTY: S5.5 と同一表示（ユーザー目視）
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `— 75/2 pass, output identical(比較行), commit c4809df`
  - 判定: FAIL なら S6 の commit を revert — PASS（fmt 0 / warning 0 / 75+2 / 比較行一致 / PhaseRunner 1つ / TTY ユーザー確認 / 一時残り 0）

## 2. S7 download 骨格と最終受入

- [x] 2.1 `download.rs` に `DownloadRequest` / `DownloadStep` / `DownloadContext` を追加し、`PhaseRunner` を実装する。`DownloadStep` は `Prepare` の1要素とし、`run` は URL 未設定を理由に `Outcome::Skipped` を返す。app は URL が無い場合 phase2 自体を呼ばない。verify: `cargo build` が通り、プロセス起動コードが無く、`rg 'impl PhaseRunner' src` が bootstrap と download の2つになる — 骨格追加、impl 2つ、unit 76
- [x] 2.2 S7.5 最終受入ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check`, `cargo build`, `cargo test`, `cargo run --quiet`, `openspec validate --specs --strict`
  - 期待: unit 76 / integration 2 が pass、S6.5 と比較して platform / runtime directory 行が完全一致（バージョン行は比較対象外）、spec 7 件が valid
  - 状態: step ごとの commit が atomic であること（`git log --oneline` で確認）。archive と clean tree は Workflow follow-up で確認する
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `— 76/2 pass, specs 7 valid, atomic commits, commit 93ee6ec`
  - 判定: FAIL なら S7 の commit を revert — PASS（fmt 0 / warning 0 / 76+2 / 比較行一致 / specs valid / 一時残り 0）

## Workflow follow-up

- レビュー満足後に3つの change を archive する
- archive と commit の完了後に `git status` が clean であることを確認する
- 挙動変更が無いため spec sync は行わず、archive 後に検証して commit する
