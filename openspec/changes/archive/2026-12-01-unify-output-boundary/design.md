# Design

## Context

リポジトリは Rust CLI として安定している。ただし TUI / 旧パネル削除後に、次の残骸が残っている。

- `ProgressState.download.logs/issues/stderr_lines` は誰も読まない
- `StateLineSink` は本番未使用、`wrap_text` はそこからしか呼ばれない
- `ProgressEvent::DownloadLine/DownloadIssue` は `StateLineSink` 以外から emit されない
- `EventShape` はテスト専用
- `ResultKey` のラベルが `cli_label()` / `panel_label()` / `ui.rs` のハードコードに分散
- 出力先が `ui::run` と `PlainLineSink` の2系統に分かれ、両者が別ハンドルで `stdout()` へ書く

Explore の調査で、ドメイン層の実態乖離が最も理解コストの高い問題と特定した。本 change は外部から観測できる ASCII 追記行を一切変えずに、責任範囲とデータ経路を実態へ合わせる。

対象外（ユーザー確認済み）: `archive/` の旧 Tauri/React 実装、CI 整備、TUI 復活、表示形式の変更。

## Goals / Non-Goals

**Goals:**

- 出力境界を `"Output"` 1箇所に集約し、すべての行が同じ writer を経由するようにする
- 未使用の状態・イベント・Sink・ヘルパーを削除し、ドメイン層を実態に一致させる
- Runtime 表示ラベルを `ResultKey` に一本化する
- 観測可能な振る舞い（ASCII 追記行の内容・順序・書式、終了コード、argv 渡し、マスキング）を維持する

**Non-Goals:**

- 表示形式の変更
- `archive/` の削除
- CI の追加
- モジュール分割の増加

## Target Architecture

```text
+---------------------------------------------------------------+
| app.rs            orchestration                               |
|   let output = Output::new(stdout(), stderr());                |
|   tokio::join!(output.render(&mut rx), pipeline(&output, ...)) |
+---------------------------------------------------------------+
        |                    |                    |
        v                    v                    v
   +---------+        +-------------+        +----------+
   | cli     |        | startup     |        | video    |
   |入力境界 |        | bootstrap   |        | download |
   +---------+        +-------------+        +----------+
        |                    |                    |
        +--------> watch::Sender<ProgressState> <--+
                          |
                          v
        +---------------------------------------------+
        | ui.rs = Output                              |
        |  - render(): 状態 -> ASCII 追記行            |
        |  - LineSink: yt-dlp 行 -> LOG 行             |
        |  - 単一 writer (out / err) を所有            |
        +---------------------------------------------+
```

責任範囲の対応:

| 責任 | 担当 | 担当しない |
|---|---|---|
| argv 保持と既定値判定 | `cli` | 解釈・実行 |
| 配置パス・platform | `core::layout` | I/O |
| 更新判定・保存状態 | `core::state` | 取得処理 |
| bootstrap 8段階 | `startup` | 表示 |
| fail-fast / halt | `phase` | 段階の内容 |
| argv 構築・マスキング | `video` | 出力先 |
| すべての端末出力 | `ui::Output` | ダウンロード処理 |
| HTTP / FS / process | `infra` | 業務判断 |

`core::progress` は「状態の形」だけを保持し、表示用の値を持ちません。

## Interfaces and Data Flow

```rust
// core/output.rs (既存 trait を維持)
pub trait LineSink {
    fn line(&self, text: &str, stderr: bool);
}

// ui.rs
pub struct Output<W: Write, E: Write> { /* out, err, stderr_lines */ }

impl<W: Write, E: Write> Output<W, E> {
    pub fn new(out: W, err: E) -> Self;
    pub fn stderr_lines(&self) -> usize;
    pub async fn render(&self, rx: &mut watch::Receiver<ProgressState>) -> Result<()>;
}

impl<W: Write, E: Write> LineSink for Output<W, E> {
    fn line(&self, text: &str, stderr: bool); // strip_ansi -> "  LOG  | output : ..."
}
```

データの流れ:

```text
bootstrap --> watch::Sender<ProgressState> --> Output::render --> out
download  --> &Output as LineSink        --> Output::line    --> out / err
```

状態の所有:

- `ProgressState` は watch channel が所有し、`Output::render` は借用のみ
- `Output` は writer と `stderr_lines` カウンタを所有する
- `bootstrap` / `download` は `Output` を共有借用するだけ

なぜ `tokio::spawn` を使わないか:

- `Output` は `RefCell` による内部可変性を持ち、`Send` ではない
- `tokio::join!` なら同一タスク内で `&Output` を共有借用でき、チャネル中継が不要
- 既存の `watch` チャネルは bootstrap → render の状態伝達にだけ使う

`ProgressState` の縮小:

```rust
pub struct DownloadDisplay {
    pub command_lines: Vec<String>,
    pub result: Option<String>,
}
```

削除するイベント: `DownloadLine`, `DownloadIssue`。`EventShape` は残すが、これらの variant は削除する。

`ResultKey` の集約:

- `cli_label()` を `label()` へリネームし、表示用の正規ラベルを 1箇所に定義
- `panel_label()` と `ResultRow::cli_line()` を削除
- `ui.rs` の `RuntimeDirectory` / `YtdlpDirectory` 上書きを廃止

## Project Structure

既存のファイル配置を維持する（再配置による利益がコストを上回らないため）。

```text
src/
  main.rs        entrypoint
  lib.rs         module roots
  app.rs         orchestration (Output を生成して join!)
  cli.rs         input boundary
  core/
    events.rs    ProgressEvent (DownloadLine/Issue を削除), EventShape
    layout.rs    platform / RuntimePaths
    output.rs    LineSink trait
    progress.rs  Stage / ProgressState / DownloadDisplay (縮小)
    result.rs    ResultKey::label() に集約
    state.rs     persisted state
    verify.rs    sha256 / manifest
    versions.rs  tool version
  infra/
    github.rs / http.rs / install.rs / process.rs / workspace.rs
  phase.rs       generic fail-fast runner
  startup/
    context.rs / stages.rs / runtime.rs / ytdlp.rs
  ui.rs          Output (render + LineSink + ASCII formatting)
  video.rs       argv / masking / DownloadRunner
```

## Decisions

### 1. 出力を `Output` 1箇所へ統合する

- 解決する問題: `ui::run` と `PlainLineSink` が別ハンドルで `stdout()` へ書き、順序が暗黙の flush 依存
- 採用案: `Output` が writer を所有し、`render()` と `LineSink` の両方を提供
- 代替案 A: 現状維持 — 書式変更のたびに2箇所を触るため採用しない
- 代替案 B: 出力を channel で1タスクへ集約 — 余分なキューと `Send` 制約が増えるため採用しない
- メリット: 出力書式と順序が1箇所で管理できる
- デメリット: `app.rs` の `run_legacy` が `spawn` から `join!` へ変わる

### 2. UI を別タスクにしない

- 解決する問題: `Output` を共有しつつ UI ループを並走させたい
- 採用案: `tokio::join!` で同一タスク内で並走
- 代替案: `Arc<Mutex<Output>>` で `spawn` — ロックと `Send` 要件が増えるため採用しない
- リスク: 片方の future がブロックすると他方も止まる。現在は I/O 待ちが中心で実害なし

### 3. 未使用の状態・イベントを削除する

- 採用案: `DownloadDisplay` を2フィールドへ縮小し、`DownloadLine/Issue` と `StateLineSink`/`wrap_text` を削除
- 代替案: 将来のために残す — 削除済み機能の残骸が理解コストを生むため採用しない
- リスク: テストの期待値更新が必要。観測可能な出力は変わらない

### 4. モジュール構成は維持する

- 採用案: 既存の `core/infra/startup/video/ui` 境界を維持し、中身の責任だけを整理
- 代替案: 新レイヤー（application / ports 等）導入 — 規模に見合わず認知負荷が増えるため採用しない

### 5. `skip_specs: true` を設定する

- 外部から観測できる振る舞いを変更しないため、架空の spec delta は作らない
- 仕様は既存の 5 capabilities を維持する

## Migration Plan

1. `ui.rs` に `Output<W,E>` を導入し、`PlainLineSink` を統合する。`run()` は互換ラッパーとして一時的に残す。
2. `app.rs` を `spawn` から `join!` へ変更し、`Output` を生成して bootstrap / download へ渡す。
3. `ProgressState` / `ProgressEvent` から未使用フィールド・variant を削除し、`StateLineSink` / `wrap_text` を削除する。
4. `ResultKey` を `label()` に集約し、`ui.rs` の上書きと `panel_label()` / `cli_line()` を削除する。
5. `run_ascii_lines` の Runtime 行描画をヘルパーへ集約する（`Output::render` 内）。
6. テスト期待値を更新し、README の表示例を実装に合わせる。
7. ゲート: fmt / build / test / clippy / validate、実端末で引数あり／なしの表示確認。

互換性: 保存済み `bootstrap-state.json`、argv、終了コード、yt-dlp 出力書式は変更しない。

## Risks / Trade-offs

- **RefCell による borrow 競合** → 各 `writeln!` は短い借用で、out と err は別フィールド。`join!` 内の同時 poll でも競合しない。
- **`Send` 制約により spawn できない** → `join!` を採用。UI がブロックすると処理全体が止まるが、現状の I/O 待ち中心では問題にならない。
- **テストが大量に期待値更新を必要とする** → 観測可能な出力は不変とし、内部イベントの期待値のみ更新する。
- **ラベル集約で表示が微妙に変わるリスク** → 既存の出力文字列をゴールデン値としてテストに残す。

## Open Questions

- なし（archive / CI / 表示変更は今回の対象外と确定済み）。
