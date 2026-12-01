# Proposal

## Why

5 つの durable spec のうち 3 つが、既に削除されたフル画面 TUI／Ratatui パネルを今も SHALL で要求しており、`openspec validate --all --strict` が green でも誤った契約を検証している。加えて、TUI 削除後に到達不能なコード・イベント経路の二重化・`core` モジュールの循環依存が残り、段階追加や表示変更の影響範囲をコードから読み取れない。

今回の再設計は、仕様を現実の観測可能な振る舞いへ戻し、責任範囲と依存方向を機能基準で再定義して、以降の変更が小さく安全に行える構造を作ることを目的とする。プロジェクトは約 2,700 行の production コードと 8 個の直接依存に収まっており、新しいレイヤーやフレームワークを増やさず、既存の良い境界（argv 非破壊、`Output` 単一境界、`Stage::ALL` 単一情報源、fail-fast、atomic install）は維持する。

## What Changes

- **仕様と実装の整合**: `cli-foundation` / `cli-progress-display` / `video-download` から、フル画面 UI、TTY 分岐、Ratatui パネル、色付き警告、折り返し、最大 10 行の打ち切り、`READY`、ドットリーダー、`+--- [` 形式の見出しを削除し、ASCII 追記行のみの契約へ更新する。**BREAKING**（仕様上の要求変更。CLI の実挙動は不変）
- **段階前提の明示化**: bootstrap の段階が前段階の成果物を欠いた場合の暗黙 `Skipped` を廃止し、失敗として理由を報告する。**BREAKING**（観測可能な挙動が変わる唯一の項目）
- **到達不能コードの削除**: コメントアウトされた TUI 起動路と `use_tui_mode`、`split_lines`、`EventShape` / `ProgressEvent::shape()`、`PhaseStarted` / `PhaseCompleted`、テスト専用の `ProgressState` 更新ヘルパー、二重化した `Stage` ラベル、常に 1 行の `DownloadDisplay.command_lines`
- **イベント経路の単純化**: download で `NoopSink` を使う `PhaseRunner` 経路を廃止し、`video` を準備／実行の 2 段階を持つ素の関数へ変更する。`Phase::Download` / `StepRef::Download` と、`app` が手動発行する `DownloadStarted` / `DownloadFinished` だけが残る
- **依存方向の整理**: `Stage` を下位の model モジュールへ分離して `core::events` ↔ `core::progress` の循環を解消し、`watch::Sender` への `EventSink` 実装を `app` へ移動して framework 依存を domain から追い出す
- **配置知識の単一化**: `RuntimePaths` にパス分類と asset 名を集約し、`infra/install.rs` の文字列比較と `cfg!(windows)` の重複を解消する
- **検証の強化**: `Output::render` の出力をゴールデン比較するテストと、README の表示例との一致テストを追加し、更新後の spec に対して `openspec validate --all --strict` を通す

## Capabilities

### New Capabilities

なし。既存 capability の境界で十分表現できるため、新規 spec は追加しない。

### Modified Capabilities

- `cli-foundation`: 引数なし TTY でフル画面 UI を起動する要求を削除し、引数・TTY の有無にかかわらず ASCII 追記行で起動する契約へ変更
- `cli-progress-display`: 見出し形式、最終行、Runtime ラベル、整列方法を実装に合わせ、フル画面 UI への切替シナリオと完了段階数の表示要求を削除
- `video-download`: Ratatui パネル、折り返し、10 行制限、色付き蓄積の要求を、ASCII 追記行・全行表示・ステータスラベルへ置換
- `runtime-bootstrap`: 段階の前提が欠落した場合に `Skipped` ではなく失敗として報告する要求を追加

## Impact

- 対象コード: `src/app.rs`, `src/phase.rs`, `src/video.rs`, `src/ui.rs`, `src/core/*`, `src/infra/install.rs`, `src/startup/stages.rs`, および各 `tests.rs`
- 依存クレート: 変更なし（既存 8 個の direct dependency のみ）。TUI / CLI パーサの追加なし
- 維持する互換性: yt-dlp argv の非破壊渡し、3 つの既定値注入とユーザー指定の優先、認証情報の表示マスク、終了コード、配置先 `<exe-dir>/.takumi-vid-dl/`、state ファイル形式、表示の ASCII 追記行フォーマット
- テスト: 既存 110 unit のうちイベント／状態／download 段階に依存するものを書き換え、ゴールデンテストを追加する。`startup` の 3^8 = 6561 通り段階テストは意味を保ったまま更新する
- 残骸: `archive/` の旧 Tauri/React アプリと未追跡の `.webm` は触らない。gitignore 済み `docs/yt-dlp_README.md` の扱いは今回の対象外
