# Design

## Context

動機と範囲は `proposal.md` を参照。ここでは設計を縛る現在の事実だけを挙げる。

- `app::run` が argv 解釈、workspace 検出、bootstrap、download、描画を直列に束ねる。`watch::Sender<ProgressState>` が bootstrap のイベント経路、`Output<W,E>` が全端末書き込みの単一境界で、yt-dlp のログは `LineSink` として同じ `Output` へ流れる。
- `phase::run_phase` は bootstrap では有効に使われているが、download では `NoopSink` に渡され、download 固有の `StepStarted` / `StepCompleted` / `Failed` / `Finished` は破棄される。表示は `app` が手動で出す `DownloadStarted` / `DownloadFinished` だけに依存している。
- `core::events` が `core::progress::Stage` を参照し、`core::progress` が `core::events` を re-export している（循環）。`core::progress` は `tokio::sync::watch::Sender` に trait を実装しており、framework 依存が domain に漏れている。
- 配置パスは `RuntimePaths` の定数と `new()` のリテラル、`infra/install.rs` の文字列比較、`cfg!(windows)` の 2 箇所に分散している。
- 11 の観測可能な振る舞いが spec に残っていない／食い違っている（TUI、Ratatui、10 行制限、色、`+--- [`、ドットリーダー、`READY` など）。ユーザー判断で TUI は復活させない。
- 制約: 新しい依存クレートを増やさない。argv の非破壊渡し、既定値の前方注入、認証情報の表示マスク、終了コード、state 形式、配置先パスは変更しない。既存 110 unit（特に 3^8 = 6561 通りの bootstrap シナリオ）の意味を維持する。

## Goals / Non-Goals

**Goals:**

- 仕様 delta（4 capability）を実装へ同期させ、再度 `openspec validate --all --strict` が通る状態にする
- イベント経路を bootstrap の 1 本に絞り、download は副作用と退出情報だけを返す素の関数にする
- `core` の循環を断ち、framework 依存を `app` へ追い出す
- `BootstrapContext` を責任ごとに分離し、「更新不要のスキップ」と「前提欠落の失敗」を区別する
- パス・asset・実行ファイル名の定義を `RuntimePaths` に一元化する
- 到達不能コードを削除し、描画結果をゴールデン比較で固定する

**Non-Goals:**

- フル画面 TUI、Ratatui、ANSI 色、スピナーの復活
- CLI 引数契約、既定値、マスキング規則、終了コード、state JSON 形式、配置先の変更
- 新しいレイヤー（hexagonal / Clean Architecture 等）や依存クレートの導入
- CI workflow の追加、`archive/`・`.webm`・`docs/yt-dlp_README.md` の削除
- 6561 通りテストのシナリオ設計そのものの作り直し（期待値の機械的更新に留める）

## Decisions

### D1. 仕様を実装へ合わせる（TUI 復活なし）

- **問題**: spec が削除済みの TUI を SHALL で要求し、validate が誤った契約を green にしている。
- **採用**: `cli-foundation` / `cli-progress-display` / `video-download` を MODIFIED で更新し、TTY 分岐・パネル・色・折り返し・10 行制限・`READY`・ドットリーダー・`+--- [` を契約から外す。実装の表示フォーマットは変えない。
- **代替案**: (a) TUI 復活 — 複数 change の削除判断を取り消し、再び複数描画モードを管理するため採用しない。(b) 現状維持 — 誤った検証が続くため採用しない。
- **トレードオフ**: 仕様履歴上は要求の削除になるが、archive に理由が残り、利用者から見える CLI 挙動は不変。

### D2. download を `PhaseRunner` から外す

- **問題**: `PhaseRunner` のイベント発行が download 側で `NoopSink` に捨てられ、`Phase::Download` / `StepRef::Download` がテスト専用になっている。
- **採用**: `video::execute(&DownloadRequest, &Workspace, &dyn LineSink) -> Result<std::process::ExitStatus>` を新設し、準備（配置確認・argv 構築・PATH 構築）と実行（子プロセス起動）を関数内部の 2 ステップにする。非ゼロ終了は `Err` ではなく `Ok(ExitStatus)` で返し、エラー理由の生成と `DownloadFinished` の発行は `app` が行う（現在の終了コード・ラベル・エラー文言を保持）。`NoopSink`、`DownloadStep`、`DownloadContext`、`Phase::Download`、`StepRef::Download` を削除する。
- **代替案**: (a) download にも `&tx` を渡して段階を表示 — ASCII ダッシュボードに download 行を追加する必要があり、表示が変わるため採用しない。(b) `NoopSink` を残す — 死んだ経路が残るため採用しない。
- **トレードオフ**: `PhaseRunner` は bootstrap 専用になり、trait の一般度が下がる。2 段階だけの分岐は関数内の素のコードで十分。

```
現在                          目標
bootstrap -> run_phase -> tx  bootstrap -> run_phase -> tx
download  -> run_phase -> X   download  -> execute() -> ExitStatus -> app
app -> DownloadStarted/Finish app -> DownloadStarted/Finish (維持)
```

### D3. イベント型を縮小し、framework 依存を追い出す

- **問題**: `PhaseStarted` / `PhaseCompleted` は状態へ反映されず、`EventShape` / `shape()` はテスト専用。`core::events` ↔ `core::progress` が循環し、`watch::Sender` の `EventSink` 実装が domain にある。
- **採用**:
  - 新規 `core/model.rs` に `Stage` / `StageStatus` / `Outcome` を置き、`events.rs` と `progress.rs` はそこから参照する（循環解消）。
  - `ProgressEvent` を `StepStarted { step: Stage }` / `StepCompleted { step: Stage, completion }` / `ResultRow` / `Failed { message }` / `Finished { elapsed }` / `DownloadStarted { command }` / `DownloadFinished { label }` に縮小。`Phase`、`PhaseStarted`、`PhaseCompleted`、`StepRef`、`EventShape` を削除。
  - `impl EventSink for watch::Sender<ProgressState>` を `app.rs` へ移動（trait は crate 内定義なので orphan rule 上問題なし）。
  - テストで必要だったイベントの形確認は、`startup/tests.rs` 内にテスト専用の比較用 enum / ヘルパーを置く。
- **代替案**: `EventShape` を残す — 本番コンシューマがなく、テストごとに production API を膨らませるため採用しない。
- **トレードオフ**: startup の期待イベント列をほぼ全件書き換える。機械的変換で吸収する。

### D4. `BootstrapContext` を分離し、前提欠落を失敗にする

- **問題**: 13 フィールドの `Option` 块で、前段階の成果欠落が `Outcome::Skipped` として現れ、更新不要のスキップと区別できない。
- **採用**: `BootstrapContext` を `state` / `workspace` / `client` / `plan` / `artifacts` / `versions` / `now` に絞り、成果物は `BootstrapArtifacts`（manifest, sums, archive, remote_tools, staged_dir, ytdlp_tag, ytdlp_artifact など）へ集約。`Stage::execute` は `plan` 由来の場合だけ `Skipped` を返し、成果物が無い場合は `anyhow!` で理由付きの失敗を返す。
- **代替案**: 段階ごとの型状態機械 — 8 段階 × 成否の組み合わせを型で表現するのは本規模に対して過剰。`Outcome` と fail-fast が既に安全性を担保しているため採用しない。
- **トレードオフ**: 観測可能な挙動が 1 点変わる（暗黙スキップ→失敗）。`runtime-bootstrap` の ADDED requirement で契約化する。

### D5. 配置知識を `RuntimePaths` に一元化

- **問題**: パス定数、`new()` のリテラル、`install.rs` の文字列比較、`cfg!(windows)` が分散し、ZIP の allow-list 判定が文字列依存。
- **採用**: `RuntimePaths` に segment 定数と `exe_suffix()` / `executable_name(tool)` を置き、`core/versions.rs` も同じ関数を使う。`infra/install.rs` は `file.enclosed_name()` を `Path` として受け取り、`strip_prefix("runtime")` 後の `Path` 比較で component を分類する。文字列 `format!` 比較を廃止する。
- **代替案**: 現状維持 — 新プラットフォームや配置変更時に 3 箇所以上の修正が必要で、allow-list の取りこぼしリスクがあるため採用しない。
- **トレードオフ**: ZIP エントリ判定の書き換えが必要。既存の path traversal テストを維持・拡張して安全性を確認する。

### D6. デッドコード削除とラベルの単一化

- TUI コメント／`use_tui_mode`、`split_lines`、`ProgressState` のテスト専用 helper（`finish_success` / `finish_error` / `abort_pending` / `resolved` / `skipped` / `failed`）、二重化した `Stage` ラベルを削除または統合する。
- `Stage::label()` に表示用ラベル（例: `os`, `runtime dl`, `yt-dlp install`）と `description()`（例: `detecting host platform`）を持たせ、`ui::stage_preflight()` のテーブルを廃止する。
- `DownloadDisplay.command_lines: Vec<String>` は常に 1 行なので `command: String` にする。
- `now_string()` は `OnceLock` に format をキャッシュする（マイクロ最適化だが 1 行程度で済む）。
- **代替案**: デッドコードを `#[allow(dead_code)]` で残す — 今回の目的（影響範囲を読めるようにする）に反するため採用しない。

### D7. 描画のゴールデンテスト

- **問題**: 直近の `Output` 統合は実端末目視のみで、描画の完全一致を自動検証していない。
- **採用**: `Output::render` から時刻文字列を引数で受ける内部関数 `write_dashboard(&self, state, started_at, finished_at)` を抽出し、固定時刻で完全な出力をゴールデン比較する。公開 API は変えない（`render` が現在時刻を渡すだけ）。README の表示例を同じ文字列へ更新する。
- **代替案**: 実時刻の出力を正規化して比較 — 脆弱なため採用しない。orchestration 全体への DI seam 追加 — テスト目的のために trait を増やすのは本規模では過剰と判断し、今回は見送る。

## Risks / Trade-offs

- [イベント型の縮小で startup の 6561 件が壊れる] → 期待値生成関数 `expected_shapes` を `Vec<ProgressEvent>` 比較へ機械変換し、各ステップ後に `cargo test` を実行する。decode/encode のロジックは触らない。
- [download の関数化で終了コード／エラー文言／ラベルが変わる] → 変更前に `--version` と失敗時の出力を控え、ゴールデンテストと回帰テストで比較する。`result_label` の判定順序は変更しない。
- [仕様から TUI 要求を消すことで履歴上の要求が減る] → proposal と archive に理由を残す。利用者が見える CLI 振る舞いは不変。
- [前提欠落を失敗にすると稀な環境で bootstrap が失敗する] → `plan` 由来のスキップは従来どおりに保ち、区別をテストで固定する。一時成果物の cleanup は失敗経路でも維持する。
- [ZIP エントリ分類の書き換えで展開対象が変わる] → 既存の allow-list / traversal テストを維持し、相対 `Path` 版でも同じ分類結果になることを検証する。
- [CI がなく回帰検証が手動に依存する] → 各ステップで `cargo fmt --check` / `build` / `test` / `clippy` / `openspec validate --all --strict` をゲートとして実行し、記録する。自動化は今回の対象外。

## Migration Plan

各ステップは 1 commit とし、途中でビルド・テストが通る状態を保つ。コード変更の前に現状の出力とテスト数を記録する（Step 0）。

```
Step 0  ベースライン記録（コード変更なし）
Step 1  デッドコード削除（振る舞い不変）           D6 の一部
Step 2  core/model 抽出・EventSink 移動・イベント縮小 D3
Step 3  download を execute() へ単純化             D2
Step 4  BootstrapContext 分離・前提欠落の失敗化     D4
Step 5  RuntimePaths への一元化                    D5
Step 6  ゴールデン描画テスト・README 更新          D7
Step 7  全ゲート → spec sync → archive
```

- データ移行は不要（state JSON 形式・配置先・引数契約は不変）。
- ロールバックはステップ単位の `git revert` で可能。次のステップへ進む前に各ゲートを通す。
- spec の main への反映（sync）は Step 7 で行い、ここで 4 capability の delta を適用する。

## Open Questions

- CI workflow の追加は以前のユーザー判断で見送っている。今回も対象外とし、後続 change で判断する。
- `docs/yt-dlp_README.md`（gitignore 済み、2,504 行）の参照者は不明。削除・更新の判断は今回の設計・タスクに影響しないため保留する。
- 実ネットワーク経由のダウンロード確認は、CI 不在のため手動ゲートとして残す。
