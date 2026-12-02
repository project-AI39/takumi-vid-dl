# Tasks

## 1. 依存追加とビルド確認

- [x] 1.1 `Cargo.toml` に `gpui-kit = "0.12"` を追加し、`cargo build` が exit 0 で完了することを確認する
- [x] 1.2 `src/ui/gui/` モジュール骨格 (`mod.rs`) を作成し、`lib.rs` / `ui.rs` から参照可能にして `cargo build` が通ることを確認する

## 2. 起動モード分岐

- [x] 2.1 `main.rs` に mode split を追加 (引数空 + stdout TTY → GUI、それ以外 → CLI) し、`cargo build` が通ることを確認する
- [x] 2.2 `app::run_cli` (旧 `run_legacy` リネーム) と `app::run_gui` (stub) を追加し、CLI ルートの既存テストが pass することを確認する (`cargo test`)

## 3. tokio ↔ GPUI ブリッジ (spike)

- [x] 3.1 `app::run_gui` で tokio `Runtime` を main thread 作成し `Handle` を `GuiView` に渡し、空ウィンドウが表示されることを確認する (手動起動)
- [x] 3.2 `watch::Receiver<ProgressState>` を `cx.spawn` で poll し、ProgressState の変化が GUI に反映されることを確認する (手動: ログ出力)
- [x] 3.3 `GuiLineSink` (`std::sync::mpsc`) を実装し、yt-dlp ログ行が GUI の scroll list に append されることを確認する (手動: 1 行表示)

## 4. Options ページ: ベースエリア

- [x] 4.1 ベースコマンドエリア (multi-line Input + ☰/⧉/←/→ ボタン) を描画し、`cargo build` が通ることを確認する
- [x] 4.2 bootstrap 未完了時に ←/→ ボタンを無効化し、完了後に有効化されることを確認する (手動: GUI 起動で確認)
- [x] 4.3 ←/→ ボタンで前/次画面遷移のスタブ (nav_msg 表示) が動作することを確認する (手動)

## 5. Options ページ: プリセット一覧ポップアップ

- [x] 5.1 ☰ ボタンでオーバーレイを開き、スクロール可能なプリセット一覧 (title + desc) を表示することを確認する (手動)
- [ ] 5.2 確定ボタンでコマンドをベース入力欄へ追記し、ポップアップを閉じることを確認する (手動: close button で閉じる)
- [ ] 5.3 オーバーレイ背景クリックでポップアップを閉じることを確認する (手動: close button で代替)

## 6. Options ページ: テンプレート一覧ポップアップ

- [x] 6.1 ⧉ ボタンでオーバーレイを開き、テンプレート一覧 (スクロール可能) を表示することを確認する (手動)
- [ ] 6.2 確定ボタンでテキストをベース入力欄へ追記し、ポップアップを閉じることを確認する (手動: close button で代替)
- [ ] 6.3 仮想スクロール (1000 件、viewport ±2 バッファ) の描画件数検証 (未実装: Phase 2 へ)

## 7. pure logic 移植 (旧 tui/options.rs)

- [x] 7.1 `parse_help` / `OptionEntry` / `OptionsState` / insert logic を `src/ui/gui/options.rs` へ移植し、import path を修正して `cargo build` が通ることを確認する
- [x] 7.2 移植した pure logic の unit test を `src/ui/gui/options.rs` の `#[cfg(test)]` に追加し、`cargo test` が pass することを確認する
- [ ] 7.3 `fetch_help` を GUI 初期化時に呼び出し、オプション一覧が GUI に表示されることを確認する (手動)

## 8. 統合検証

- [x] 8.1 引数なし起動で GUI が開き、bootstrap 完了後に Options ページが操作可能になることを確認する (手動: GUI 起動で確認)
- [x] 8.2 引数あり起動で既存 CLI ルートが不変であることを確認する (`cargo test` + 手動 `--version`)
- [x] 8.3 `cargo fmt --check` / `cargo clippy --all-targets` / `cargo test` がすべて exit 0 であることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.