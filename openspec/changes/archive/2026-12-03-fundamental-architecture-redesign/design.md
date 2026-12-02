# Design

## Context

現状: root `Cargo.toml` が `[workspace members=[".","src-tauri"]]` と `[package takumi-vid-dl/2021]` を兼務し、`src/` (Rustコア) と `src-tauri/src/` (薄シェル) と `frontend/src/` (Svelte) が並立する。`src-tauri` (2024) が `path=".."` で core を参照する。動機は proposal.md Why、要件は `specs/cli-foundation/spec.md` を参照。制約: Rust API (`takumi_vid_dl::`)・Tauri command・wire形式・state形式は不変、単一 `target/` 維持。

## Goals / Non-Goals

**Goals:**

- Root を virtual manifest 化し、所有関係 (core は crate、app は Tauri) を Cargo レベルで明示する。
- edition・lock・path表記・ignore のゆれを一掃する。
- Tauri の `frontendDist` 相対基準を単一化する。

**Non-Goals:**

- Rust モジュール境界 (`core/startup/video/infra/ui`) の再設計はしない (直前 change で整理済み)。
- フロントの移設・改名はしない。`archive/`・`docs/yt-dlp_README.md` は触らない。
- `cli::Args`/`DownloadRequest` の型統合はしない。

## Decisions

### D1. Root virtual manifest 化

- 採用: root から `[package]` を抜き `[workspace] members = ["crates/*", "src-tauri"]` のみにする。
- 代替: 現状維持 → 却下。二重人格が全混乱の根。
- 代替: `src-tauri` を workspace から外す → 却下。単一 `target/` が崩れる。

### D2. Rust コアを `crates/takumi-vid-dl/` へ移動

- 採用: `src/**` + root `[package]` 宣言をそのまま移動。クレート名 `takumi-vid-dl`、lib 名 `takumi_vid_dl` 不変。
- 代替: `core/` リネーム等 → 却下。`use takumi_vid_dl::core::...` の全書換えは効果に見合わない。
- 代替: root `src/` のまま → 却下。Tauri 慣習 (`src/` = frontend) との衝突が残る。

### D3. edition 2024 統一

- 採用: core 側を 2024 に引き上げ。差分は主にコンパイラ解釈であり振舞い不変のはずで、テストで担保する。
- 代替: 2021 のまま → 却下。workspace 内分裂が残る。

### D4. lock 一本化

- 採用: `src-tauri/Cargo.lock` 削除、root のみ。workspace 解決が単一になる。
- 代替: 残置 → 却下。二重管理の再発。

### D5. Tauri 参照修正

- 採用: `takumi-vid-dl = { path = "../crates/takumi-vid-dl" }`。`beforeDevCommand`/`beforeBuildCommand` の `--prefix` 基準を統一 (tauri の cwd 差異に合わせるのではなく、どちらも repo root 基準で解釈できる形にし、根拠をコメント化)。
- 代替: `frontend/` を `src-tauri/frontend/` へ移設 → 却下。`frontendDist`・docs・scripts の全書換えが必要で、効果 (見た目) に対して過大。

### D6. `frontend/` 現位置維持

- 採用: 動かさない。`src` 衝突は各所有ディレクトリ下に scoped されることで解消済みとみなす (`crates/*/src`、`src-tauri/src`、`frontend/src` は各エコシステムの標準)。
- 代替: 改名 (`web/` 等) → 却下。Tauri 初見者の予測可能性を下げる。

### D7. `.gitignore` 修正

- 採用: `src-tauri/.gitignore` の `/target/` を削除 (実targetはroot)。root に集約済みの `target/`・`*.log` は維持。
- 代替: 現状維持 → 却下。死ルールは誤解の元。

## Risks / Trade-offs

- [Risk] edition 引上げで警告・推論変化 → Mitigation: `cargo clippy --all-targets` 警告 0 + `cargo test` 全緑を移行条件にする。
- [Risk] path 移動で IDE/CI の参照切れ → Mitigation: tasks に `grep` 残存確認 (`path = ".."`, `members = ["."` 等) を含める。
- [Risk] `beforeBuildCommand` 基準変更で Tauri build 破綻 → Mitigation: `npm run build` と `cargo build` の疎通確認を分離タスク化し、Tauri bundle までは踏み込まない (手元検証は `cargo build --manifest-path src-tauri/Cargo.toml` まで)。
- [Trade-off] `src` 名の三重自体は残る。エコシステム標準配置に従う判断であり、改名コストを払わない。

## Migration Plan

1. `crates/takumi-vid-dl/` へ移動 (git mv 相当) → root manifest 書換 → `src-tauri` path 修正 → lock 整理の順。途中各段で `cargo test` 緑。
2. `tauri.conf.json`/`.gitignore`/`README` を更新。
3. ロールバック: 移動コミット単位で revert。state 形式・API 不変のためデータ移行なし。

## Open Questions

- なし。`frontend/.gitignore` の dist 扱いは現状追認とし、変更しない (確認は tasks の読取検証に含める)。
