# Tasks

## 1. 依存とモジュール基盤

- [x] 1.1 `Cargo.toml` に `tokio`、`reqwest`、`serde`、`serde_json`、`sha2`、`zip`、`time`、`ratatui`、`crossterm`、`anyhow` を追加する。`cargo check` が成功し、依存が解決されること。
- [x] 1.2 design.md の関数設計表に沿って `bootstrap`、`platform`、`preflight`、`state`、`http`、`verify`、`archive`、`runtime`、`ytdlp`、`versions`、`ui` のモジュール骨格と公開関数、`Stage` / `StageStatus` を追加する。`cargo fmt --check` と `cargo check` が成功し、各モジュールが1つの関心事だけを担当していること。

## 2. プラットフォーム判定と preflight

- [x] 2.1 `platform::detect()`、`runtime_asset()`、`ytdlp_asset()` を追加し、6通りすべてと未対応組み合わせの unit test を書く。`cargo test platform` が成功すること。
- [x] 2.2 `preflight::check()` を追加し、実行ファイル基準の配置先、書き込み権限、state ファイル、asset 名、チェックサム情報の取得元を network access 前に検証する。一時ディレクトリを使った unit test で、不足時に HTTP 要求が発生しないことを確認できること。

## 3. runtime 取得・比較・配置

- [x] 3.1 `http::fetch_json()`、`download_stream()`、`is_retryable()` を追加し、User-Agent、timeout、status code 検査、進捗イベントを備える。`cargo test http` で status 判定とイベント発行の unit test が成功すること。
- [x] 3.2 `verify::parse_sha256sums()`、`verify_hash()`、`validate_manifest()` と `runtime::compare_components()` を追加し、Node.js / FFmpeg / ffprobe を個別に比較する。`cargo test verify` で正常系、改ざん検知、FFmpeg のみ新版のケースが成功すること。
- [x] 3.3 `archive::extract_runtime()` と `install_atomic()`、`runtime::install_changed()` を追加し、更新が必要なコンポーネントだけを配置する。ZIP entry を `runtime/` 配下に制限し、Unix 実行権限を付与し、原子配置する。`cargo test archive` で不正パス拒否と更新不要ファイルの mtime 保持を確認できること。

## 4. yt-dlp nightly 取得と state

- [x] 4.1 `state::load()`、`save()`、`needs_check()` を追加し、コンポーネント別に `installed_version`、`last_checked_at`、`last_updated_at` を保持する。既定チェック間隔を1日とし、`cargo test state` で1日未満は API を呼ばず、1日以上で呼ぶ unit test が成功すること。
- [x] 4.2 `ytdlp::fetch_latest()`、`select_asset()`、`install()` を追加し、1日経過後に最新版でない場合だけ asset を取得する。SHA2-256SUMS 検証と原子配置を行い、`cargo test ytdlp` で asset 選択と checksum 検証の unit test が成功すること。
- [x] 4.3 `is_retryable()` を使った上限付き指数バックオフを追加する。`cargo test retry` で 403 / 429 / 5xx の再試行回数と失敗終了の unit test が成功すること。
- [x] 4.4 `state::mark_checked()` と `mark_updated()` を分離し、時刻更新ルールを実装する。間隔内は据え置き、最新確認・更新成功時は `last_updated_at` を前進、取得・検証・配置失敗時は据え置く。`cargo test state` で4つのシナリオすべてが成功すること。

## 5. バージョン確認と表示整形

- [x] 5.1 `versions::check_all()` と `run_version()` を追加し、配置済みの Node.js、FFmpeg、ffprobe、yt-dlp を絶対パスで起動する。`cargo test versions` で4ツール分の起動と抽出の unit test が成功すること。
- [x] 5.2 `versions::first_line()` を追加し、FFmpeg / ffprobe は先頭行、Node.js / yt-dlp は版行だけを返す整形と、失敗時のツール名付きエラーを実装する。`cargo test versions` で複数行出力と失敗例の unit test が成功すること。

## 6. Ratatui 進捗画面

- [x] 6.1 `ui::render()` を追加し、alternate screen を使わず、段階・状態行・進捗バー・最新ログ行だけを描画する。`cargo test ui` で `TestBackend` による描画 test が成功すること。
- [x] 6.2 `ui::run()` を追加し、ダウンロード進捗と段階変更を `mpsc` で受け取り、100ms ごとに再描画する。`cargo test ui` で進捗イベント後にバーが更新される test が成功すること。
- [x] 6.3 `TerminalGuard` を追加し、raw mode と端末復元を RAII で管理する。`cargo test terminal` で正常・異常の両経路で復元される unit test が成功すること。

## 7. 既存起動の置き換えと統合確認

- [x] 7.1 `src/main.rs` を `bootstrap::run()` 起動へ置き換え、`tests/hello_world.rs` を新しい既定起動テストへ置き換える。`cargo test` が成功し、既定起動で `Hello, world!` が出力されないこと。
- [x] 7.2 Windows x64 で `cargo run --quiet` を実行し、取得・配置・バージョン確認が進捗画面に表示され、配置先に `runtime/` と `yt-dlp/` が作られることを確認する。2回目の起動では state により1日以内の余計な GitHub API 要求がなく、`last_updated_at` が据え置かれること。
- [x] 7.3 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、全チェックが終了コード 0 で、working tree に意図しない変更がないことを確認する。

## 8. yt-dlp 配置先の統一

- [x] 8.1 `ytdlp::install()` と `ensure()` の配置先・既存判定を `<exe-dir>/yt-dlp/` から `<exe-dir>/runtime/yt-dlp/` へ変更する。`cargo test ytdlp` が成功し、配置先が `runtime/yt-dlp/` であることを確認できること。
- [x] 8.2 `versions::tool_paths()` の yt-dlp 実行パスを `runtime/yt-dlp/` に変更し、unit test の期待値も更新する。`cargo test versions` が成功すること。
- [x] 8.3 既存の `target/debug/yt-dlp/yt-dlp.exe` を `target/debug/runtime/yt-dlp/` へ移動し、`cargo run --quiet` でバージョン確認と状態維持を確認する。`last_updated_at` が変わらず、配置先が `runtime/yt-dlp/` になっていること。

## 9. .takumi-vid-dl への集約

- [x] 9.1 `Preflight` に `app_root = <exe-dir>/.takumi-vid-dl` を追加し、state・tmp・runtime の共通基準に変更する。`cargo test preflight` が成功し、`app_root` 配下に3つが揃うことを確認できること。
- [x] 9.2 `archive::extract_runtime()` / `install_atomic()` / `runtime::ensure()` の展開・配置先を `app_root/runtime` に変更し、unit test の期待値を更新する。`cargo test archive` が成功すること。
- [x] 9.3 `ytdlp::install()` / `ensure()` の配置先と既存判定を `app_root/runtime/yt-dlp` に変更し、unit test の期待値を更新する。`cargo test ytdlp` が成功すること。
- [x] 9.4 `versions::tool_paths()` の4ツールのパスを `app_root/runtime/...` に変更し、unit test の期待値を更新する。`cargo test versions` が成功すること。
- [x] 9.5 既存の `<exe-dir>/runtime/` を `<exe-dir>/.takumi-vid-dl/runtime/` へ移動し、`cargo run --quiet` でバージョン確認と state 維持を確認する。EXE 隣には実行ファイルと `.takumi-vid-dl/` だけが残ること。

## Workflow follow-up

- レビュー後に `openspec verify` で実装を確認し、承認されてから change を archive して4つの capability を main specs に反映する。
- push は明示的な依頼があるまで行わない。
