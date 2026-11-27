# Tasks

## 1. 段階モデルと共有状態

- [x] 1.1 `src/progress.rs` を追加し、`Stage` / `StageStatus` / `Outcome` / `ProgressState` を定義する。`Stage::ALL` に8段階（yt-dlp install を含む）を列挙し、`cargo test progress` で件数とラベルを確認すること。
- [x] 1.2 `ProgressState` に段階状態・`ResultData`・エラー・`finished` を持たせ、状態更新メソッドを追加する。`cargo test progress` で遷移が1段階につき1回だけであることを確認すること。
- [x] 1.3 `ResultData` に platform、runtime directory、Node.js / FFmpeg / ffprobe / yt-dlp の行と経過時間を持たせる。`cargo test progress` で完了時に1回だけ設定されることを確認すること。
- [x] 1.4 `BootstrapContext` に state / preflight / client / 一時成果物 / manifest / `changed` / version 行を持たせ、段階間データをすべて ctx 経由で受け渡す。`cargo test progress` で各スロットの書き込みと読み取りが1回ずつであることを確認すること。

## 2. BootstrapPlan と skip 判定

- [x] 2.1 `BootstrapPlan` に `runtime_needed` / `ytdlp_needed` だけを持たせ、起動時に1回だけ計算して不変にする。`ytdlp_current` は最新 tag 取得後に決まるため ctx に置く。`cargo test bootstrap` で各判定が1回だけ行われることを確認すること。
- [x] 2.2 `RuntimeChecksum` が `ctx.changed` を設定し、`RuntimeExtract` / `RuntimeInstall` が再計算せず参照する。`cargo test bootstrap` で plan が不変のままチェック済み段階が誤って skip にならないことを確認すること。
- [x] 2.3 `yt-dlp` の skip 判定を `ctx.ytdlp_current` に集約し、`YtdlpDownload` / `YtdlpInstall` が同じ判定を共有する。`cargo test bootstrap` で両段階の状態が一致することを確認すること。
- [x] 2.4 `BootstrapPlan` を不変に保ち、`state::mark_checked` と `state::save` を `RuntimeDownload` / `YtdlpDownload` の `execute()` へ移す。`cargo test bootstrap` でチェック済み状態が1回だけ保存されることを確認すること。

## 3. Orchestrator と状態公開

- [x] 3.1 `bootstrap.rs` に orchestrator を実装し、`Stage::ALL` を順番に `run_stage()` で実行して `watch::Sender<ProgressState>` へ状態を公開する。`cargo test bootstrap` で実行順と状態遷移を確認すること。
- [x] 3.2 成功時・失敗時の両方で `result` / `error` と `finished` を同じ状態更新で設定する。`cargo test bootstrap` でエラー時に UI が終了できる状態になることを確認すること。
- [x] 3.3 `main` を wiring だけに限定し、元の `watch::Sender` を明示的に drop して **UI を先に** orchestrator を後に起動し `JoinHandle` を回収する。`cargo test` で既存の戻り値契約が維持され、初期描画が全部 pending になることを確認すること。

## 4. 描画専任 UI への分離

- [x] 4.1 `ui::run()` を `watch::Receiver<ProgressState>` のみを待つループへ変更し、bootstrap future を直接ポールしないようにする。ループ前に pending パネルを1回描画する。`cargo test ui` で状態が変わらない間はスピナーのみ進むことを確認すること。
- [x] 4.2 `render_panel(&ProgressState, frame)` を端末・tokio 非依存の純粋関数として切り出す。`cargo test ui` で段階・Result・Summary の描画を状態入力だけで検証すること。
- [x] 4.3 `PanelWriter` の ANSI カーソル移動をパネル内に限定し、実行開始行とプロンプトを触らないことを test で確認する。`\x1b[2J` / `\x1b[H` が残らないこと。
- [x] 4.4 非 TTY では出力済み段階数を追跡し、状態更新ごとに `Stage::ALL` を走査して未出力の完了行／失敗行を出し、`finished` で結果行を出力する。`cargo run --quiet` で全段階の完了行が欠けず、ANSI エスケープと bare CR がないことを確認すること。
- [x] 4.5 Summary の完了段階数を `Stage::ALL` から算出し、表示不可能な段階が加算されないようにする。`cargo test ui` で `8/7` のような分母不一致が起きないことを確認すること。

## 5. ダウンロードと同期処理の境界

- [x] 5.1 `http::download_stream()` を `download_bytes()` と `download_to_file()` へ分割する。前者は checksums / manifest の小さなテキスト、後者は ZIP / yt-dlp binary を一時ファイルへ `tokio::io::copy` で書き込み、取得中に SHA-256 を1回だけ更新する。`cargo test http` で7箇所の呼び出しが振り分けられ、ハッシュが一致することを確認すること。
- [x] 5.2 `archive::extract_runtime()` と配置処理を path 入力へ変更し、`spawn_blocking` で実行する。`cargo test archive` で展開・配置の既存テストが通ることを確認すること。
- [x] 5.3 成功時に一時ファイルを削除する。失敗時の削除は 7.3 で対応する。`cargo test runtime` で成功時に残置がないことを確認すること。
- [x] 5.4 `versions::check_all()` を `tokio::process::Command` へ移す。`cargo test versions` で first line 出力と失敗時エラーが維持されることを確認すること。
- [x] 5.5 `yt-dlp install` を `Stage::ALL` の一部として実行し、skip 時は `Outcome::Skipped` を返す。`cargo test ytdlp` で段階状態が `skip` / `done` のいずれかになることを確認すること。

## 6. 統合検証

- [x] 6.1 実 TTY でフルダウンロードを実行し、ZIP 取得・展開・バージョン確認の間もスピナーが止まらず、段階が飛ばずに表示されることを確認する。
- [x] 6.2 実 TTY で最新状態から起動し、スキップ段階が `skip` で表示され、Summary が `8/8` 相当になることを確認する。
- [x] 6.3 実 TTY で実行開始行とシェルプロンプトが残り、完了後にスピナーと余分な空白が残らないことを確認する。
- [x] 6.4 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 7. 失敗時の堅実化（fail-fast 維持）

- [x] 7.1 `progress.rs` に `StageStatus::Aborted` を追加し、`finish_error()` がエラー理由と取得済み `ResultData` の両方を保持する。`cargo test progress` で Aborted が完了段階数に算入されないことを確認すること。
- [x] 7.2 `bootstrap.rs` の失敗時に、まだ `Pending` の段階を `Aborted` に変換してから `finished` を公開する。後続段階を実行しない fail-fast を維持する。`cargo test bootstrap` で失敗以降が実行されないことを確認すること。
- [x] 7.3 一時 ZIP / yt-dlp / 展開ディレクトリの削除を orchestrator の全終了パスで行う。`cargo test bootstrap` で成功・失敗のどちらでも `tmp` に残らないことを確認すること。
- [x] 7.4 `ui.rs` で Aborted を `–` / `halt` として描画し、失敗時も取得済み Result 行を表示する。`cargo test ui` で部分 Result と Summary の `FAILED` を確認すること。
- [x] 7.5 実 TTY で失敗シナリオ（例: バイナリを消して Version check を失敗させる）を実行し、fail-fast・halt 表示・部分 Result・一時ファイル残りなし・プロンプト保持を確認する。

## Workflow follow-up

- レビュー後に `openspec verify` で実装を確認し、承認されてから change を archive する。
- push は明示的な依頼があるまで行わない。
