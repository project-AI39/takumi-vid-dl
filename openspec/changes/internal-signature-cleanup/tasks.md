# Tasks

前提: `output-boundary-cleanup` が archive 済みで、unit 94 / integration 2、spec 5件を基準とする。外部挙動（出力・入力・終了コード）は不変であること。

## 1. PhaseRunner のシグネチャを絞る

- [x] 1.1 `PhaseRunner::run` から `sink` と `partial` を削除し、`now` を `BootstrapContext` のフィールドへ移す。verify: `cargo build` が通り、trait の引数が `step` と `ctx` だけであること
- [x] 1.2 `run_phase`、bootstrap / download の両実装、`app` と `startup` の呼び出し元を新しいシグネチャへ更新する。verify: `cargo build` が通り、`app.rs` に download 用の `OffsetDateTime` が残っていないこと
- [x] 1.3 `startup/tests.rs` と `cli/tests.rs` のテスト用 runner を更新し、6561 イベント列オラクルが pass することを確認する。verify: `cargo test all_6561_outcome_scripts` が pass すること
- [x] 1.4 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（trait 引数 step+ctx のみ / app に OffsetDateTime なし / 94+2 / 6561 pass / fmt 0 / warning 0）

## 2. download の準備状態を集約する

- [x] 2.1 `Prepared { argv, path, path_env }` を追加し、`DownloadContext` を `Option<Prepared>` だけにする。verify: `DownloadContext` に個別の `Option` フィールドが残っていないこと
- [x] 2.2 `Prepare` が `Some(Prepared)` を設定し、`Execute` が `take()` して `run_ytdlp` へ渡す形へ変更する。verify: `cargo test` が pass し、Execute の個別 `None` 検査が消えていること
- [x] 2.3 S2 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（DownloadContext は request + Option<Prepared> のみ / Execute の個別 None 検査 0 / 94+2）

## 3. 最終受入

- [x] 3.1 全ゲートを通し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` 94+2（追加分を含む pass）/ 6561 pass / 非TTY の ANSI・bareCR なし / 引数なし起動の比較行一致 / 実 TTY の表示がユーザー確認で従来どおり / `openspec validate --all --strict` pass（5 spec + 1 change） — PASS（94+2 / fmt 0 / warning 0 / 6561 pass / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認 / validate 6件）
