# Tasks

前提: この change が最初に適用される。後続 change のゲートは、ここで記録する S0.5 と S2.5 の結果を基準にする。

## 1. S0.5 ベースライン取得

- [x] 1.1 S0.5 現在のテスト件数・非 TTY 出力・実 TTY 表示を基準として記録し、design.md に基準値を追記する。verify: `cargo test` が unit 71 / integration 2 で、`cargo run --quiet` の出力と実 TTY の開始行・パネル・プロンプトが保存されていること。バージョン行は日次チェックとネットワークに依存するため、比較対象は platform / runtime directory 行と明記すること — 71/2 pass, ANSI/bareCR false, 基準値を design.md へ記録

## 2. S1 型の所属整理とテスト module 分離

- [x] 2.1 `http.rs` を `net.rs` へ、`verify.rs` を `integrity.rs` へリネームし、`lib.rs` の module 宣言を更新する。verify: `cargo build` が通り、`rg 'pub mod (http|verify);' src/lib.rs` が 0 件 — git mv 実施、全参照更新、warning 0
- [x] 2.2 `TempArtifact` を `net.rs` の `DownloadedFile` へ移し、`bootstrap.rs` とテストの `http::client()` を含む全参照を更新する。verify: `cargo build` が warning 0 で成功し、`rg 'progress::TempArtifact' src` が 0 件 — 型を net.rs へ移動、全参照更新、warning 0
- [x] 2.3 `verify::Tools` を `integrity.rs` の `ToolVersions` へ移し、全参照を更新する。verify: `cargo test` が通り、`rg 'verify::Tools' src` が 0 件 — 型名を ToolVersions へ改名、71/2 pass、warning 0
- [x] 2.4 `BootstrapContext` と `BootstrapPlan` を `bootstrap.rs` へ移し、`progress.rs` から `preflight` / `verify` / `versions` への依存を消す。verify: `cargo build` が通り、`progress.rs` の import にそれらが無いこと — 定義を bootstrap.rs へ移動、progress.rs の import は Duration のみ、71/2 pass
- [x] 2.5 未使用の `download_bytes(label)`、`runtime::asset_name`、`tool_paths` の `let _ = platform` を削除し、`download_bytes` の呼び出し側（`runtime.rs` / `ytdlp.rs` / テスト）もシグネチャへ合わせて更新する。verify: `cargo build` が warning 0 で成功する — 3点削除、呼び出し側更新、warning 0
- [x] 2.6 大きな3モジュールのテストを `bootstrap/tests.rs` / `ui/tests.rs` / `progress/tests.rs` へ分離する（他のモジュールのインライン テストは据え置き）。verify: `cargo test` が unit 71 / integration 2 のまま通り、この3ファイルに `#[cfg(test)] mod tests;` だけが残る — 3モジュール分離、71/2 pass
- [x] 2.7 S1.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check && cargo build && cargo test`
  - 期待: warning 0 / unit 71 / integration 2 / 一時ディレクトリ残り 0
  - 静的: `rg 'progress::TempArtifact|verify::Tools' src` が 0 件
  - 差分: `git show --stat HEAD` が移動・改名・未使用削除のみで、その他のロジック変更が無い
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `— 71/2 pass, warning 0, commit ef76fb5`
  - 判定: 全部 PASS で S2 に着手。FAIL なら S1 の commit を revert — PASS（fmt 0 / warning 0 / 71+2 / 静的残存 0 / 一時残り 0）

## 3. S2 workspace 集約

- [x] 3.1 `preflight.rs` を `workspace.rs` へリネームし、`RUNTIME_TAG` / `RUNTIME_SUMS` / `RUNTIME_MANIFEST` / `YTDLP_SUMS` の4定数を移行し、`lib.rs` の module 宣言を更新する。verify: `cargo build` が通り、`preflight.rs` が存在せず、`rg 'pub mod preflight;' src/lib.rs` が 0 件 — Workspace/discover へ改名、全参照置換済み
- [x] 3.2 `workspace.rs` に `RuntimePaths`（node / ffmpeg / yt-dlp / manifest）を追加する。verify: `cargo build` が通り、`RuntimePaths` の unit test が全プラットフォームのパスを生成する — 6プラットフォーム分を検証、unit 72
- [x] 3.3 `versions.rs` / `ytdlp.rs` / `runtime.rs` / `archive.rs` のパス生成を `RuntimePaths` 参照へ置換する。verify: `cargo test` が通り、`rg 'runtime/(yt-dlp|node|ffmpeg)' src` が `workspace.rs` 以外 0 件 — 定数参照へ置換、残存は workspace.rs の定義のみ
- [x] 3.4 `bootstrap.rs` / `runtime.rs` / `ytdlp.rs` と `bootstrap/tests.rs` の `preflight::check` / `preflight::RUNTIME_*` / `Preflight` 型参照を `workspace` 側へ置換する。verify: `cargo test` が通り、`rg 'preflight::|\bPreflight\b' src` が 0 件 — Workspace/discover へ統一、残存 0
- [x] 3.5 S2.5 検証ゲートを実行し、結果を task 行へ追記する。verify: 下記の全条件が PASS
  - 実行: `cargo fmt --check`, `cargo build`, `cargo test`, `cargo run --quiet`
  - 期待: S0.5 と比較して platform / runtime directory 行が完全一致。バージョン行は日次チェックとネットワークに依存するため比較対象外
  - 一時: `Get-ChildItem -Path $env:TEMP -Filter 'bootstrap-outcome-matrix-*'` が 0 件
  - 証跡: `— 出力一致(比較行), 72/2 pass, commit 264cb83`
  - 判定: 全部 PASS で `event-driven-progress` に着手。FAIL なら S2 の commit を revert — PASS（fmt 0 / warning 0 / 72+2 / 比較行一致 / 静的残存 0 / 一時残り 0）

## Workflow follow-up

- レビュー満足後に change を archive する
- 挙動変更が無いため spec sync は行わず、archive 後に検証して commit する
