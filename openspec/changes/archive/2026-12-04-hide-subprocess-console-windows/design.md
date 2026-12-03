# Design

## Context

- release ビルドでは `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` により console なしで起動する。
- `infra/process.rs` の `run_version` (tokio::process::Command) と `run_ytdlp` (tokio::process::Command)、`core/help.rs` の `fetch_help` (std::process::Command) が subprocess を起動している。
- Windows で `Command::new` のデフォルトは `CREATE_NO_WINDOW` (0x08000000) が未設定のため、console ウィンドウが作成される。

## Goals / Non-Goals

**Goals:**
- Windows 上で subprocess 起動時に console ウィンドウを表示しない
- 既存の stdout/stderr キャプチャ挙動を維持

**Non-Goals:**
- Linux/macOS への影響（`#[cfg(windows)]` でガード）
- subprocess の出力方法の変更
- Rust/CLI behavior の変更

## Decisions

### D1: `std::os::windows::process::CommandExt::creation_flags` を使用

Windows 限定で `creation_flags(0x08000000)` (CREATE_NO_WINDOW) を設定する。`tokio::process::Command` と `std::process::Command` の両方が `CommandExt` を実装している。

```rust
#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

// tokio::process::Command
let mut cmd = Command::new(path);
#[cfg(windows)]
cmd.creation_flags(CREATE_NO_WINDOW);

// std::process::Command
let mut cmd = Command::new(path);
#[cfg(windows)]
cmd.creation_flags(CREATE_NO_WINDOW);
```

代替: `DETACHED_PROCESS` (0x00000008) も検討したが、CREATE_NO_WINDOW の方が subprocess の stdout/stderr をキャプチャする用途に適している。

### D2: 適用箇所

- `infra/process.rs`: `run_version` (tokio::process::Command) と `run_ytdlp` (tokio::process::Command)
- `core/help.rs`: `fetch_help` (std::process::Command)

## Risks / Trade-offs

- [Risk] `creation_flags` が Windows 以外でコンパイルエラー → Mitigation: `#[cfg(windows)]` ガード
- [Risk] tokio::process::Command の `creation_flags` が tokio のバージョンで利用不可 → Mitigation: tokio 1.x では利用可能（CommandExt 実装済み）

## Migration Plan

1. `infra/process.rs` に `#[cfg(windows)]` import と `creation_flags` を追加
2. `core/help.rs` に同様に追加
3. `cargo build --workspace` と `cargo test --workspace` で検証
4. release build で smoke（console ウィンドウが出ないことを確認）

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\hide-subprocess-console-windows\design.md