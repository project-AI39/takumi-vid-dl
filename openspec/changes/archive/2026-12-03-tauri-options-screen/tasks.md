# Tasks

## 1. Rust 側 parse_help の移植

- [x] 1.1 git 履歴から `src/ui/tui/options.rs` の `parse_help` / `OptionEntry` / `fetch_help` を `src/core/help.rs` (新規) に移植し、ratatui 依存を除去して `cargo build` が通ることを確認する
- [x] 1.2 `fetch_ytdlp_help` Tauri command を `src-tauri/src/lib.rs` に追加し、`parse_help` の結果を `Vec<OptionEntry>` (serde) で返すことを確認する (cargo build)

## 2. テンプレート読み込み

- [x] 2.1 `load_templates` Tauri command を追加し、`app_root/templates.txt` を読み込んで `Vec<String>` を返すことを確認する (ファイル不存在時は空 Vec)
- [x] 2.2 `templates.txt` のサンプルを作成し、コマンドが内容を返すことを確認する (手動: target/debug/.takumi-vid-dl/templates.txt)

## 3. Svelte Options ページ

- [x] 3.1 Options.svelte を作成し、コマンド textarea + ☰/⧉/←/→ ボタンが表示されることを確認する (npm run build)
- [x] 3.2 yt-dlp オプション一覧ポップアップ (overlay + scroll) を実装し、fetch_ytdlp_help の結果が表示されることを確認する (手動: tauri dev)
- [x] 3.3 オプション選択でコマンド textarea に `--long <METAVAR>` が追記されることを確認する (手動)
- [x] 3.4 テンプレート一覧ポップアップを実装し、load_templates の結果が表示されることを確認する (手動)
- [x] 3.5 テンプレート確定でコマンド textarea にテキストが追記されることを確認する (手動)
- [x] 3.6 ←/→ ボタンで画面遷移のスタブ (navMsg 表示) が動作することを確認する (手動)
- [x] 3.7 bootstrap 未完了時に ←/→ ボタンを無効化することを確認する (手動)

## 4. 統合検証

- [x] 4.1 `cargo tauri dev` で Options ページが表示され、bootstrap が完了することを確認する (手動)
- [x] 4.2 引数あり起動で CLI ルートが不変であることを確認する (`cargo build --bin takumi-vid-dl` + `--version`)
- [x] 4.3 `cargo fmt --check` / `cargo clippy --all-targets` / `cargo test` がすべて exit 0 であることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.