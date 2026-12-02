# Design

## Context

See `proposal.md` - Why. 現在は CLI バイナリ (`src/main.rs` → `app::run()`) と Tauri バイナリ (`src-tauri/src/main.rs`) が別々。ユーザーは 2 つのバイナリの使い分けを知る必要がある。

## Goals / Non-Goals

**Goals:**
- Tauri バイナリが CLI 引数を検出し、args present → CLI モード、args empty → GUI モードで動作する。
- ビルド/実行コマンドを `package.json` scripts で統一する。
- README にビルド/実行手順を記載する。

**Non-Goals:**
- src/ の Rust ライブラリの変更 (不変)。
- frontend/ の変更 (不変)。

## Decisions

### D1: Tauri バイナリでの CLI モード分岐

`src-tauri/src/main.rs` で `std::env::args()` をチェック。args がある場合は `AllocConsole()` で console を確保し、`tokio::runtime::Runtime` で `takumi_vid_dl::app::run_cli` を実行。args がない場合は Tauri GUI を起動。

- 代替案: 2 バイナリのまま → ユーザーが混乱。単一バイナリが UX 的に優れる。

### D2: AllocConsole

Windows で `windows_subsystem = "windows"` のバイナリは console がない。CLI モード時に `kernel32::AllocConsole()` を呼んで stdout/stderr を確保する。release ビルドでも動作する。

### D3: package.json scripts

ルートに `package.json` を作成:
- `dev`: `npm --prefix frontend run dev`
- `build`: `npm --prefix frontend run build`
- `tauri:dev`: `npx tauri dev`
- `tauri:build`: `npx tauri build`
- `cli:build`: `cargo build --bin takumi-vid-dl`
- `cli:run`: `cargo run --bin takumi-vid-dl --`

### D4: Cargo.toml bin 定義

`[[bin]]` で `takumi-vid-dl` (src/main.rs) と `takumi-vid-dl-gui` (src-tauri, 別クレート) を明示。src-tauri は独立クレートなので Cargo.toml は src-tauri/Cargo.toml で定義済み。

## Risks / Trade-offs

- [AllocConsole の制限] → console 出力が別ウィンドウに表示される。GUI モードでは console なし (windows_subsystem)。
- [2 バイナリのビルド] → `cargo build` (CLI) + `cargo tauri build` (GUI) の 2 ステップ。package.json scripts で統一。

## Open Questions

なし。