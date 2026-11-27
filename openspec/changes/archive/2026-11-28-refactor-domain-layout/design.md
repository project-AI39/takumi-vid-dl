# Design

## Context

動機は `proposal.md` を参照。この change が3つの中で最初に適用され、S0.5 と S2.5 の記録が後続 change の比較基準になる。現状は `progress.rs` が `Stage` / `ProgressState` に加えて `BootstrapContext` / `BootstrapPlan` / `TempArtifact` を保持し、`http` / `runtime` / `ytdlp` がその `TempArtifact` を参照している。また `verify.rs` が `Tools` を所有し、`runtime/yt-dlp` / `runtime/node` / `runtime/ffmpeg` というパス文字列が `ytdlp.rs` / `versions.rs` / `archive.rs` に分散している。テストは `bootstrap.rs` に約1,000行同居している。

## Goals / Non-Goals

**Goals:**

- 各ドメイン型を「生成・所有するモジュール」へ配置し、参照方向を一方向にする
- `progress.rs` を状態と結果表示だけの純粋モジュールにする
- exe 相対パスの定義を一箇所へ集約する
- 本番ファイルを開いたときに実装だけが読める状態にする

**Non-Goals:**

- イベント化・`run_phase` 汎化・app 境界の導入（後続 change）
- UI の描画・出力文字列の変更
- ダウンロード処理の追加
- spec の変更（挙動が不変のため）

## Decisions

### 1. `TempArtifact` は `net.rs` が所有し `DownloadedFile` へ改名する

`http::download_to_file` が生成する値なので、生成側が型を持つ。`progress` への参照を消すことで `net → progress` の逆依存が解消する。

代替案: 新規 `domain.rs` に置く。却下。1型のためのモジュールを増やし、所有者が不明確になるため。

### 2. `Tools` は `integrity.rs` が `ToolVersions` として所有する

マニフェストの JSON スキーマをデシリアライズするのは `integrity.rs` なので、そこが型を持つ。`state.rs` は永続状態の `ComponentState` を持つだけに留める。

代替案: `state.rs` へ置く。却下。wire 形式と永続形式の関心が混ざるため。

### 3. `BootstrapContext` / `BootstrapPlan` は `bootstrap.rs` へ移動する

これらは段階実行の入出力で、UI の状態ではない。`progress.rs` から出すことで `progress` は `preflight` / `verify` / `versions` への依存を失い、葉に近づく。`bootstrap.rs` 内に置けば参照はローカルで完結する。

代替案: `progress.rs` に再エクスポートを残す。却下。依存方向が見かけ上残り、次の change で混乱の原因になるため。

### 4. `preflight.rs` を `workspace.rs` へ統合し `RuntimePaths` を設ける

exe 相対の配置を決める責務を1モジュール에集約する。`RuntimePaths` は `node_dir` / `ffmpeg_dir` / `ytdlp_dir` / `ytdlp_exe(platform)` / `manifest_path` を提供し、`versions.rs` / `ytdlp.rs` / `archive.rs` はそこを参照する。

代替案: `preflight.rs` は残し、別に `paths.rs` を足す。却下。パスの所有者が2つになり、今回解消したい分散が再発するため。

### 5. テストは兄弟 `tests.rs` へ分離する

`src/bootstrap/tests.rs` / `src/ui/tests.rs` / `src/progress/tests.rs` に置き、本番ファイルには `#[cfg(test)] mod tests;` だけを残す。Rust の module 解決により private helper はそのまま参照できる。

代替案: `tests/` の integration test へ移す。却下。private な helper を public にする必要があり、API が広がるため。

## Risks / Trade-offs

- [移動による import 漏れでビルドが壊れる] → Gate S1.5 で `cargo build` と静的 grep を実行。失敗時は S1 の commit を revert する
- [パス文字列の取り残しで 特定プラットフォームだけ壊れる] → Gate S2.5 で `runtime/...` 文字列が `workspace.rs` 以外に無いことを確認
- [挙動が静かに変わる] → S0.5 でベースラインを保存し、Gate S2.5 で出力を完全一致比較
- [テスト分離で helper の可視性が変わる] → 同一 module 配下に置くことで回避。ゲートでテスト件数が 71 + 2 のままであることを確認

## S0.5 基準値

- テスト: unit 71 / integration 2、warning 0（S2 で `RuntimePaths` の test が1件増え、S2.5 以降は unit 72 / integration 2）
- 非 TTY 出力（比較対象は platform / runtime directory 行のみ。バージョン行は日次チェックとネットワークに依存するため比較対象外）:
  - `platform: windows-x64`
  - `runtime directory: D:\mycode\takumi-vid-dl\target\debug\.takumi-vid-dl\runtime`
- 非 TTY フラグ: exit 0 / ANSI なし / bare CR なし
- 実 TTY: 開始行・パネル・プロンプトは従来どおり（ユーザー確認済み）。この change では表示変更を行わない

## Migration Plan

1. `S0.5` ベースライン取得（テスト件数・非 TTY 出力・実 TTY 表示）
2. `S1` 型の移動・改名・未使用削除・テスト module 分離 → `S1.5` 検証ゲート
3. `S2` `workspace.rs` 集約 → `S2.5` 検証ゲート

各 step は1 commit とし、ゲート失敗時はその commit を revert してから再開する。ゲートの具体的な内容は `tasks.md` を参照。
