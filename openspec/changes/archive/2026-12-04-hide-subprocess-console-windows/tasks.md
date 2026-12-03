# Tasks

## 1. subprocess の console ウィンドウ抑制

- [x] 1.1 `infra/process.rs` の `run_version` と `run_ytdlp` に `#[cfg(windows)]` で `creation_flags(0x08000000)` を追加し、`cargo build --workspace` が exit 0 であることを確認する
- [x] 1.2 `core/help.rs` の `fetch_help` に同様に追加し、`cargo build --workspace` が exit 0 であることを確認する

## 2. 検証

- [x] 2.1 `cargo test --workspace` と `cargo clippy --all-targets` が警告 0 で exit 0 であることを確認する
- [x] 2.2 release build で exe を起動し、黒い console ウィンドウが表示されないことを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\hide-subprocess-console-windows\tasks.md