# Design

## Context

See `proposal.md` - Why. 既存の Rust コア (`core`/`startup`/`video`/`infra`/`phase`/`cli`/`app`) は UI から分離済み。`app::run()` (CLI エントリ) は discovery + run_cli を実行する。Tauri バックエンドは `takumi-vid-dl` ライブラリを path 依存で再利用する。WebView2 158.x はインストール済み。Node 24 / npm 12 は利用可能。

## Goals / Non-Goals

**Goals:**
- Tauri 2 + Svelte 5 の foundation を構築し、`cargo tauri dev` で空ウィンドウ + bootstrap 成功を確認する。
- gpui-kit コードを完全除去する。
- CLI バイナリ (`src/main.rs`) と Tauri バイナリ (`src-tauri`) を共存させる。

**Non-Goals:**
- 5 画面フルの実装 (Options/Run 等) は後続 change。
- CLI ↔ GUI の 1 バイナリ化は後続 change。
- shadcn-svelte コンポーネントの本格導入は後続 change (foundation では最小ページ)。

## Decisions

### D1: ディレクトリ構成

`src-tauri/` (Tauri バックエンド) + `frontend/` (Svelte 5) をプロジェクトルートに追加。`src/` (Rust lib+bin) は不変。Tauri は `takumi-vid-dl = { path = ".." }` でライブラリを参照。

### D2: Tauri command の async + Channel

Tauri 2 の `Channel<T>` を command 引数に受け取り、frontend にストリーム送信。`bootstrap(channel)` は `startup::run` を spawn し、`TauriEventSink` が channel に ProgressEvent を送る。`run_ytdlp(argv, channel)` は `video::execute` を spawn し、`TauriLineSink` が channel に LogLine を送る。

### D3: EventSink の Tauri 実装

`TauriEventSink` は `Channel<ProgressEvent>` (serde Serialize 必要) を保持。`emit()` で `channel.send(event)` を呼ぶ。ProgressEvent に `#[derive(Serialize)]` を追加する (core 変更、harmless)。

### D4: gpui-kit 完全除去

`src/ui/gui/` ディレクトリ削除、`Cargo.toml` から `gpui-kit` 削除。`EventSink: Send + Sync` bound と TestSink Mutex 化は残す (harmless, 将来有用)。

### D5: CLI バイナリの維持

`src/main.rs` と `Cargo.toml` の `[[bin]]` は不変。`cargo build --bin takumi-vid-dl` で CLI バイナリがビルドされる。Tauri バイナリは `src-tauri` クレートで別ビルド。

### D6: フロントエンド scaffold

Vite + Svelte 5 (TypeScript) + Tailwind 4。shadcn-svelte は foundation では最小 (button のみ)。`tauri.conf.json` の `devUrl: http://localhost:5173`, `frontendDist: ../frontend/dist`。

## Risks / Trade-offs

- [Tauri 2 Channel API の安定性] → Tauri 2.0+ で安定。ドキュメントに従う。
- [ProgressEvent の Serialize] → core に `serde` derive を追加 (harmless)。
- [gpui-kit revert の影響] → `src/ui/gui/` と Cargo.toml のみ。core/startup/video/infra は不変。
- [2 バイナリの UX] → Phase 1 では許容。将来 1 バイナリ化を検討。

## Migration Plan

1. `src/ui/gui/` 削除、`Cargo.toml` から `gpui-kit` 削除、`cargo build` / `cargo test` 確認。
2. `@tauri-apps/cli` をインストール (`npm install -D @tauri-apps/cli`)。
3. `npx tauri init` で `src-tauri/` scaffold。
4. `frontend/` に Vite + Svelte 5 + Tailwind 4 scaffold。
5. `src-tauri/Cargo.toml` に `takumi-vid-dl = { path = ".." }` 追加。
6. `src-tauri/src/lib.rs` に最小 Tauri command (`greet`) 実装。
7. `cargo tauri dev` で smoke test (ウィンドウ表示 + bootstrap 成功)。
8. CLI バイナリのビルド・動作確認 (`cargo build --bin takumi-vid-dl` + `--version`)。

## Open Questions

なし (スコープ・CLI 共存・ディレクトリ構成は探索で確定済み)。