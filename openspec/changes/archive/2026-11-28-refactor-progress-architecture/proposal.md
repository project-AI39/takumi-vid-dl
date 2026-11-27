# Proposal

## Why

UI と bootstrap 処理が同じ async task で `select!` を回しているため、ZIP のハッシュ計算・展開・ファイルコピー・`Command::output()` のような同期処理の間はスピナーの ticker がポールされず、ダウンロード中に表示が凍る。溜まった段階イベントは処理終了後に一気に適用され、段階が飛んで見える。さらに段階ラベルが producer と UI で別管理のため、`yt-dlp install` が表示されないままカウントだけされ `8/7 stages` となる。局所的な `yield_now()` 追加では根本解消にならず、設計ごと整理する必要がある。

## What Changes

- 段階を共有の `Stage` enum として定義し、実行順と表示順の唯一の情報源にする。
- bootstrap を順番を司る orchestrator task とし、`ProgressState` を `tokio::sync::watch` で公開する。
- UI を描画専任 task に分離し、bootstrap future を直接待たない。スピナーは UI ローカルの ticker で回す。
- 文字列ベースの `Started` / `Finished` / `Failed` イベントを廃し、段階ごとの状態遷移をラッパーが1回だけ状態へ反映する。
- skip 判定を起動時に1回だけ計算して共通 plan とし、各段階はその plan を読むだけにする。
- ダウンロードを一時ファイルへストリーミングし、取得中にハッシュを計算する。ZIP 展開・配置は `spawn_blocking`、バージョン確認は `tokio::process::Command` へ移す。
- 完了結果とエラーを状態に含め、UI は `finished` を見て最終パネルを1回確定する。
- fail-fast は維持する。失敗時に未実行の段階は `wait` ではなく未実行（`halt`）として確定し、完了段階数には算入しない。
- 一時成果物（ZIP / yt-dlp / 展開ディレクトリ）は成功・失敗のどちらでも削除する。
- 失敗時も `Result` セクションに取得済みの platform / runtime directory / version 行を表示する。
- Summary の段階数を段階レジストリから算出し、表示されない段階がカウントされる問題を解消する。
- 視覚デザインと非 TTY の行出力形式は変更しない（失敗時は取得済みの値だけを出力する）。実行開始行とシェルプロンプトの保持も変更しない。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `cli-progress-display`: 長時間の同期処理中もスピナーが継続すること、段階状態が単一のレジストリから導かれること、完了状態が状態として公開されることを要求へ追加する。

## Impact

- `src/ui.rs`: イベント適用ロジックを削除し、状態を受け取る純粋な描画とパネル書き込みへ分離する。失敗時の部分 Result 描画を含む。
- `src/bootstrap.rs`: 共通 plan の計算、orchestrator、UI の wiring、失敗時のクリーンアップと未実行段階の確定に責任を限定する。
- `src/runtime.rs` / `src/ytdlp.rs` / `src/http.rs` / `src/archive.rs` / `src/versions.rs`: 一時ファイルへのストリーミング、ハッシュの取得中計算、`spawn_blocking` / async API への移行、段階実行の共通ラッパー利用。
- `src/progress.rs`（新規）: `Stage` / `StageStatus` / `ProgressState` の定義。失敗時の未実行状態と部分結果の保持を含む。
- 依存関係は `tokio` / `ratatui` の既存範囲内。新規 crate は追加しない。
- `openspec/specs/cli-progress-display/spec.md`: スピナー継続性と段階状態の契约を更新する。
