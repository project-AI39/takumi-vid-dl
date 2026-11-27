# Tasks

前提: `refactor-domain-layout` の S2.5 が PASS 済みであること。S3.5 以降の出力比較は、その時点の S2.5 出力を基準にする。

## 1. S3 Result の構造化

- [x] 1.1 `progress.rs` に `ResultKey` / `ResultRow` を追加し、`cli_label` / `panel_label` / `display_value` を実装する。verify: ラベルと `" Copyright"` 除去の unit test が通り、既存の出力文字列が再現される   2 test 追加、labels/cli_line/表示値を検証
- [x] 1.2 `ResultData.lines` を `rows` へ置換し、`result_lines()` と UI の `split_once(": ")` / `pretty_label` / 文字列検索を削除する。verify: `cargo test` が通り、`rg 'split_once(": ")|pretty_label' src` が 0 件   ResultRow へ集約、74/2 pass、残存 0
- [x] 1.3 S3.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo test`, `cargo run --quiet`, 実 TTY 起動
  - 期待: 非 TTY の platform / runtime directory 行が S2.5 と文字単位で一致。バージョン行はネットワーク依存のため比較対象外
  - TTY: `Platform / Runtime / Node.js / FFmpeg / ffprobe / yt-dlp` が表示され、`FFmpeg` 行に ` Copyright` が残らない（ユーザー目視）
  - 証跡: `  出力一致(比較行), 74/2 pass, commit 11c1ef4`
  - 判定: 比較対象の文字列変更は禁止。変更があれば S3 を revert   PASS（fmt 0 / warning 0 / 74+2 / 比較行一致 / TTY ユーザー確認 / ANSI・bareCR なし）

## 2. S4 イベントと法則テストの併走追加

- [x] 2.1 `ProgressEvent` / `EventSink` / `ProgressState::apply` を追加する。イベント型は `PhaseStarted` / `PhaseCompleted` を含む phase 対応の形で定義し、これを S4 の土台とする（書き込み口が唯一になるのは S5）。verify: `apply` の unit test が Running→確定・abort・部分 Result を再現する   Phase/Completion/EventShape を追加、apply test 通过
- [x] 2.2 `orchestrate_with` の署名を `&impl EventSink` 受け取りへ拡張し、`run_stage` で emit と既存 `send_modify` を並行させる。本番は watch へ apply する sink、テストは記録と watch への apply を両方行う composite sink を渡す。verify: `cargo test` が通り、旧 `assert_state` が 24 件・6561 件ともに pass   EventSink 実装経由で旧状態検証も pass、75/2
- [x] 2.3 `TestSink` と `Event::shape()` / `expected_shapes(script)` / `assert_laws` を追加し、旧 `assert_state` と併存で 6561 件へ適用する。比較は `elapsed` と `ResultRow.value` を落とした `EventShape` 列で行い、ResultRow は key の並びだけを期待値に置く。verify: 新旧 both の検証が 6561 件で pass し、実行時間が数秒以内   6561 件で both pass、0.35s
- [x] 2.4 `stages_publish_running_then_terminal` を watch サンプリングからイベント列の直接断言へ置換し、`ObservingRunner` とその専用 helper `collect_transitions` を削除する。verify: テストが pass し、両シンボルが `bootstrap/tests.rs` から消える   Started/Completed が1回ずつ・開始が確定に先行することを直接検証、旧 helper 削除
- [x] 2.5 S4.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo test`, `cargo test all_6561_outcome_scripts -- --nocapture`
  - 期待: 旧 `assert_state` と新 `assert_laws` が両方 6561 件で pass
  - 変異確認: 一時的に `emit` を二重化して法則テストが fail することを確認し、必ず戻す
  - 証跡: `  6561 both pass, 260ms, mutation detected, commit 981cc80`
  - 判定: FAIL なら S4 の commit を revert。S5 に進む前に必ず二重 emit を戻す   PASS（fmt 0 / warning 0 / 75+2 / both pass / 変異で fail 確認後に復元済み）

## 3. S5 書き込み口の統一と UI 終了条件の変更

- [x] 3.1 直接 `send_modify` を全廃し、`emit → apply` 経由に統一する。verify: `rg 'send_modify' src` が `EventSink` の実装内のみになる   progress.rs の EventSink 実装1箇所のみ
- [x] 3.2 panel / plain の両描画ループを「ストリーム閉鎖で最終描画して終了」へ変更する。`finished` は最終表示のスタイル判定として残す。view は ResultRow を内部へバッファし、ストリーム閉鎖時にまとめて出力して、現在の非 TTY 出力順を維持する。verify: `cargo test` が通り、UI 終了テストが tx drop 後の終了を検証し、非 TTY の Result 行が完了時にまとめて出る   両ループを閉鎖条件へ統一、非TTY出力一致・ANSI/bareCR なし
- [x] 3.3 `Expected` / `expected_from_script` / `expected_from_codes` / 手書き期待値カラムを廃し、`assert_laws` へ集約する。`rejects_malformed_expected_codes` も廃止されるため unit は 75 → 74 になる。verify: 24 件・6561 件が単一の法則で pass し、`cargo test` が unit 74 / integration 2 になる   旧オラクル全廃、24件/6561件が assert_laws へ集約、74/2
- [x] 3.4 S5.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo test`, 非 TTY 起動, 実 TTY 起動
  - 静的: `rg 'send_modify' src` が `EventSink` 実装内のみ、`rg 'state.finished' src/ui.rs` が終了条件に使われていない
  - 非 TTY: ANSI エスケープ 0 / bare CR 0。platform / runtime directory 行が S3.5 と一致
  - TTY: 開始行とプロンプトが残り、最終パネルが1回だけ描画されスピナーが残らない（**ユーザー承認必須**）
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `  74/2 pass, TTY approved, commit 30d2d2f`
  - 判定: ここが唯一の表示変更ゲート。FAIL なら S5 の commit を revert   PASS（fmt 0 / warning 0 / 74+2 / 比較行一致 / ANSI・bareCR なし / TTY ユーザー確認 / 一時残り 0）

## Workflow follow-up

- レビュー満足後に change を archive する
- 挙動変更が無いため spec sync は行わず、archive 後に検証して commit する
