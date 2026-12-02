# Tasks

## 1. FFI 境界の修復 (P0)

- [x] 1.1 `video::DownloadRequest::from_argv` を新設し `cli::Args::parse_from` 相当の `--` 前走査に一本化する (`cargo test video::` で既存テストが緑であること)
- [x] 1.2 Tauri `run_ytdlp` の `wants_*=true` 固定を 1.1 経由の判定に置換し、ユーザー指定時の重複注入が無いことを単体テストで確認する (`cargo test` が緑であること)
- [x] 1.3 `App/Run/Execution.svelte` の argv 受渡しを配列にし、`split(/\s+/)` を削除して引用符・日本語パスが 1 トークンで渡ることを目視+`npm run build` で確認する (`npm run build` が exit 0 であること)
- [x] 1.4 `Options.svelte` の `insertTemplate` 未定義を解消し、死コード (`closeAndInsert`、ダミー 1000 件、`navMsg`) を整理して `svelte-check` が exit 0 であること

## 2. Tauri 境界とフロント整理 (P1)

- [x] 2.1 `src-tauri/src/lib.rs` に `resolve_workspace()` を新設し 5 コマンドの複写を置換する (`cargo build --manifest-path src-tauri/Cargo.toml` が exit 0 であること)
- [x] 2.2 `bootstrapDone` ゲートを復活させ、bootstrap 失敗時に次画面遷移しないことをブラウザ目視で確認する (`npm run build` が exit 0 であること)
- [x] 2.3 `svelte-check` を手動検証手順として README に追記し、記載コマンドがそのまま実行できること

## 3. Bootstrap 実行の分割 (P2)

- [x] 3.1 `Stage::execute` の runtime 系 4 腕を小関数に移し、保存タイミングを変えず `cargo test startup::` が緑であること
- [x] 3.2 ytdlp 系 2 腕を小関数に移し、`stages.rs` を分岐表に留めて `cargo test` が緑であること
- [x] 3.3 `PhaseRunner` の汎化を Stage 専用に縮小または文書化し、`cargo clippy --all-targets` が警告 0 であること

## 4. ASCII 行生成の共通化 (P2)

- [x] 4.1 `ui.rs` から `render_state() -> Vec<String>` を抜き出し、`render` と `write_dashboard` が共用して golden テストの差分がゼロであること (`cargo test ui::` が緑であること)
- [x] 4.2 `--headers` 全文表示の扱いを spec/README のどちらかに統一し、`openspec validate --strict` が pass すること

## 5. 型安全の整理 (P3)

- [x] 5.1 `State` を `BTreeMap<Component,_>` 化し旧 JSON 互換層+round-trip テストを追加して `cargo test core::` が緑であること
- [x] 5.2 `RuntimePaths` 重複定数を 4 件に削減し、`cargo test` と `cargo build` が緑であること

## 6. ドキュメントと統合検証

- [x] 6.1 README のバイナリ名・起動条件・ビルドコマンド是正と `tauri-dev.log` gitignore、`archive/` 案内板を追加して記載コマンドが実行できること
- [x] 6.2 `cargo fmt --check`、`cargo test`、`npm --prefix frontend run build`、`cargo build --manifest-path src-tauri/Cargo.toml`、`openspec validate --all --strict` がすべて exit 0 であること

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
