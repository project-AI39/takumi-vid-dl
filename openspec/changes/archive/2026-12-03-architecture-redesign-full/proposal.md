# Proposal

## Why

直前2 changes で repo 配置の大物 (virtual manifest、`crates/` 移動、edition/lock 一本化) と Rust 層の重複 (判定一本化、行生成共通化、型安全化) は解消済みである。本 explore で要件起点に再評価した結果、残るのは小粒の構造重複 4 件のみであり、根本的な再配置に見合う問題は検出されなかった。今、振舞いを変えずに締め直す必要がある。

## What Changes

- `cli::Args` → `video::DownloadRequest` の手書 field copy を `From` 実装に畳む (判定規則自体は不変)。
- Copyright 除去規則を `core::result::display_value` 側に一本化し、`startup::result_rows` 側の除去を素通しにする (表示結果不変。golden テストで担保)。
- 死コード削除: Tauri `greet` command (フロント参照ゼロを確認済み)、`Run.svelte` の `navMsg` (宣言のみを確認済み)。
- `infra::workspace::discover` 内の純粋検証 (asset 名空検査) を mkdir 系副作用より前に移す。副作用自体は変えない。
- 上記いずれも外部振舞い・API・wire 形式・state 形式を変更しない。改名・移動・層追加・trait 新設は行わない。`in-progress` の `architecture-consolidation` と同範囲であり、本 change がその上位計画として吸収する。

## Capabilities

### New Capabilities

- なし。

### Modified Capabilities

- なし。spec 6 件の要求文に変更はない。本 change は `skip_specs: true` (純粋な内部整理) とする。spec と実装の乖離は本 explore で未検出であり、`openspec validate --all --strict` 6 passed が根拠である。

## Impact

- 影響: `crates/takumi-vid-dl/src/app.rs` (`download_request`/`From`)、`crates/takumi-vid-dl/src/startup.rs` (`result_rows`)、`crates/takumi-vid-dl/src/infra/workspace.rs` (`discover` 順序)、`src-tauri/src/lib.rs` (`greet` 削除)、`frontend/src/Run.svelte` (`navMsg` 削除)。依存追加なし。`archive/`・`docs/yt-dlp_README.md` は対象外。
- 既存の `architecture-consolidation` change (0/6 tasks、未着手) と範囲が重なるため、本 change の archive 時にそちらを破棄または先に archive する判断が必要である。
