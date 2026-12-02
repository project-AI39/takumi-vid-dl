# Tasks

## 1. gpui-kit の完全除去

- [x] 1.1 `src/ui/gui/` ディレクトリを削除し、`src/ui.rs` の `pub mod gui;` を削除して `cargo build` が通ることを確認する
- [x] 1.2 `Cargo.toml` から `gpui-kit = "0.12"` を削除し、`cargo build` / `cargo test` が通ることを確認する
- [x] 1.3 `openspec/changes/gui-options-screen/` を archive し、`openspec validate --all --strict` が通ることを確認する

## 2. 前提条件のインストール

- [x] 2.1 `npx tauri --version` が成功することを確認する (tauri-cli 2.13.0)
- [x] 2.2 WebView2 が利用可能であることを確認する (158.0.4370.45)

## 3. Tauri バックエンドの scaffold

- [x] 3.1 `npx tauri init` で `src-tauri/` を生成し、`cargo build --manifest-path src-tauri/Cargo.toml` が通ることを確認する
- [x] 3.2 `src-tauri/Cargo.toml` に `takumi-vid-dl = { path = ".." }` を追加し、ビルドが通ることを確認する
- [x] 3.3 `src-tauri/src/lib.rs` に最小 Tauri command (`greet`) を実装し、ビルドが通ることを確認する
- [x] 3.4 `ProgressEvent` に `#[derive(serde::Serialize)]` を追加し、`cargo build` が通ることを確認する

## 4. フロントエンドの scaffold

- [x] 4.1 `frontend/` に Vite + Svelte 5 + TypeScript を scaffold し、`npm run dev` で dev server が起動することを確認する
- [x] 4.2 Tailwind CSS 4 を導入し、基本スタイルが適用されることを確認する
- [x] 4.3 shadcn-svelte を導入し、Button コンポーネントが表示されることを確認する
- [x] 4.4 `tauri.conf.json` の `devUrl` / `frontendDist` を設定し、`cargo tauri dev` で Svelte ページが表示されることを確認する

## 5. IPC の基礎 (bootstrap コマンド)

- [x] 5.1 `TauriEventSink` (AppHandle.emit) を実装し、`bootstrap` command で `startup::run` を呼び出す
- [x] 5.2 フロントエンドから `bootstrap` を invoke し、進捗イベントが受信できることを確認する (手動: tauri dev で確認)
- [x] 5.3 `TauriLineSink` (AppHandle.emit) を実装し、`run_ytdlp` command で `video::execute` を呼び出す

## 6. 統合検証

- [x] 6.1 `cargo tauri dev` で Tauri ウィンドウが開き、bootstrap が完了することを確認する (手動)
- [x] 6.2 引数あり起動で CLI ルートが不変であることを確認する (`cargo build --bin takumi-vid-dl` + `--version`)
- [x] 6.3 `cargo fmt --check` / `cargo clippy --all-targets` / `cargo test` がすべて exit 0 であることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.