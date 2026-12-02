# Proposal

## Why

gpui-kit 0.12 は Windows でビルド可能だが、コンポーネント API が低レベルで (TextareaState の window 依存、仮想スクロールの自前 windowing 等)、5 画面規模の GUI 拡張コストが見合わない。Tauri 2 + Svelte 5 + shadcn-svelte に切り替え、CLI と GUI で Rust コアを共有する軽量構成にする。引数なし起動で GUI (Tauri)、引数ありで CLI (ASCII) という関係を維持する。

## What Changes

- `Cargo.toml` から `gpui-kit` 依存を削除し、`src/ui/gui/` モジュールを完全除去する (revert)。
- `src-tauri/` に Tauri 2 バックエンドを新設する。`takumi-vid-dl` ライブラリ (core/startup/video/infra) を path 依存で共有し、Tauri command (`bootstrap`, `run_ytdlp`) と Tauri event (progress/log) を提供する。
- `frontend/` に Svelte 5 + Vite + Tailwind 4 + shadcn-svelte を scaffold する。
- `src/` の Rust ライブラリと CLI バイナリ (`src/main.rs`) は不変。CLI モード (args present) は ASCII 追記行ルートを維持。
- `gui-options-screen` change は superseded として archive (gpui-kit 版を置換)。
- Tauri バイナリは `windows_subsystem = "windows"` でコンソールなし。CLI バイナリは console subsystem のまま。

## Capabilities

### New Capabilities

- `gui-wizard`: Tauri 2 ベースの対話 GUI。引数なし起動で Tauri ウィンドウを開き、bootstrap 進捗・オプション指定・実行ログ・結果を表示する。Phase 1 では foundation (空ウィンドウ + smoke test) のみ。

### Modified Capabilities

なし (CLI 契約は不変)。

## Impact

- Affected code: `Cargo.toml` (gpui-kit 削除), `src/ui/gui/` (削除), `src-tauri/` (新規), `frontend/` (新規)。
- Dependencies: `@tauri-apps/cli` (npm devDep), Tauri 2 (Cargo), Svelte 5 / Vite / Tailwind 4 / shadcn-svelte (npm)。
- Prerequisites: Node 24 (available), WebView2 158 (available), Rust MSVC (available)。`@tauri-apps/cli` のインストールが必要。
- Unchanged: `src/core/*`, `src/startup/*`, `src/video/*`, `src/infra/*`, `src/phase.rs`, `src/cli.rs`, `src/app.rs` (run/run_cli) のドメインロジック。`src/ui/` の ASCII CLI 描画。
- Risk: Tauri 2 の Channel<T> IPC と Svelte 5 の reactivity の統合検証が必要。Phase 1 の smoke test で確認する。