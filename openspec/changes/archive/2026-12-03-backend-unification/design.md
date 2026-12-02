# Design

## Context

See proposal.md Why. Current state (verified read-only): root is a virtual manifest (`members = ["crates/*", "src-tauri"]`); Rust core lives in `crates/takumi-vid-dl` (edition 2024, single root lock, single root `target/`); Tauri shell (`src-tauri/`: `tauri.conf.json`, `build.rs`, `capabilities/`, `icons/`, `gen/schemas` only, `src/{main,lib}.rs`) owns entry + 5 commands via `resolve_workspace()`; frontend owns 4 screens with array-based argv handoff. Constraints: no behavior/API/wire/state change; binary name `takumi-vid-dl-gui` unchanged; `openspec validate --all --strict` 6 passed; push only on explicit request.

## Goals / Non-Goals

**Goals:**

- root 直下を `frontend/` (Svelte) と `backend/` (Rust+Tauri 一体) に分け、配置が責任分担と一致する状態にする。
- `crates/` の単一クレート体制を解消し、参照経路 (`path = "../crates/..."`) を単純化する。
- `archive/` を削除し、現行構成への混同の種を消す (git 履歴には残る)。

**Non-Goals:**

- `frontend/` の root 溶接は行わない (Tauri 既定形への寄せは別判断。現状の hooks は動作実績あり)。
- `identifier` (`com.tauri.dev`) の変更は行わない (公開前対応として対象外)。
- `cli::Args`/`DownloadRequest` の型統合、`ProgressEvent` の分離は行わない。
- mobile 対応 (`gen/` の android/ios 初期化) は行わない (`gen/` は schemas のみを確認済み)。

## Decisions

### D1. 目標配置: `backend/` 単一 package + `frontend/` 維持 (7.2)

```
root/  ([workspace] members=["backend"], [package] なし、orchestrator package.json)
+-- backend/      ([package] takumi-vid-dl-gui, edition 2024)
|     Cargo.toml / build.rs / tauri.conf.json
|     capabilities/ icons/ gen/
|     src/main.rs (CLI/GUI分岐) + src/lib.rs (Tauri app + 全モジュール宣言)
|     src/{app,cli,core,infra,phase,startup,ui,video}/
+-- frontend/     (不変: package.json, vite, index.html, src/, dist/)
+-- target/      (単一継続。workspace 経由)
+-- Cargo.toml / Cargo.lock (root、単一継続)
削除: crates/ (移動の結果), archive/ (git rm), tauri-dev.log (ignored実ファイル)
維持: .agents/ openspec/ docs/ frontend/ の中身
```

- 採用理由: Tauri が要求する中身 (`tauri.conf.json`+`build.rs`+`capabilities/`+`icons/`) はディレクトリ名に依存しない (CLI は設定ファイルの存在で解決することを公開ソースで確認済み)。`frontendDist: ../frontend/dist` は sibling 関係が保たれるため不変。
- 代替: `src-tauri` 維持 → 却下。歴史的名称が残り、本 change の目的が達成できない。
- 代替: root package 化 (backend を root に混ぜる) → 却下。virtual manifest の巻き戻しで二重人格・edition 分裂が復活する。
- 代替: `frontend/` の root 溶接 → 却下。`node_modules/`+`dist/`+`index.html` が root に並び、`package.json` 統合 (orchestrator scripts との競合整理) が必要になる。効果は見た目の標準適合のみ。

### D2. 単一クレート統合 (7.3)

- 採用: `crates/takumi-vid-dl/src/**` を `backend/src/` に移動し、`backend/src/lib.rs` にモジュール宣言を集約。`use takumi_vid_dl::` → `use crate::` に置換。`main.rs` の `takumi_vid_dl::app::run()` → `app_lib::app::run()` (1行)。
- `[lib]` 名 `app_lib` と crate-type (`staticlib/cdylib/rlib`) は維持する (mobile 互換のため変更しない)。`[package]` 名 `takumi-vid-dl-gui` も維持し、バイナリ名を変えない。
- deps 統合: 両クレートの重複 (`tokio` full、`serde`/`serde_json`) は一本化する。edition は 2024 で統一済み。
- 代替: lib を `backend/core.rs` 的な別名にする → 却下。`use` 経路の全書換えが増えるだけで意味がない。
- テストは `src/**/tests.rs` ごと移動し、実行経路だけが `cargo test -p takumi-vid-dl-gui` / `--workspace` に変わる。テスト内容の変更はしない。

### D3. ワークスペースは単一 member で維持

- 採用: root `Cargo.toml` は `[workspace] members = ["backend"]` のみにする。`cargo build` (root) と単一 `target/` がそのまま活きる。
- 代替: workspace 廃止 + `.cargo/config.toml` の `target-dir` → 却下。設定が1箇所増えるだけで得るものがない。
- 代替: `members` に frontend を入れる → 不可。npm package は Cargo member になれない。

### D4. 参照更新は機械的一覧化する

- 更新対象 (repo 横断 grep で確定済み): root `Cargo.toml` members、root `package.json` の manifest path (`backend/Cargo.toml`)、README のビルド章・配置章、`src-tauri/.gitignore` → `backend/.gitignore` に移動、`cli-foundation` spec 文言 (本 change の specs delta)。
- 更新不要 (相対関係が保たれるため): `tauri.conf.json` の `frontendDist`/`beforeDevCommand`/`beforeBuildCommand`、`capabilities/`・`icons/`・`gen/` の中身、`frontend/` 以下のすべて。

### D5. 削除物の扱い

- `archive/`: tracked のみで ignored 残留なしを確認済み。`git rm -r` で削除し、履歴に残す。
- `tauri-dev.log`: `*.log` で ignore 済みの実ファイル。削除する (ビルド・実行に影響なし)。
- `crates/`: `git mv` の結果として消滅する。空ディレクトリの後始末は不要。

## Risks / Trade-offs

- [Risk] capabilities 解決の `src-tauri` 決め打ち報告 (2025-12) → Mitigation: 検証はしごに `tauri dev` smoke と `tauri info` (config discovery の疎通) を必須化する。失敗時は本 change を revert し、改名だけ見送る代替案 (D1 の `backend/` 化を取り下げ、`crates/` 統合のみ行う) に切り替える。
- [Risk] mobile `gen/` の将来初期化が `backend/gen` を想定外とする → Mitigation: 現状 `gen/` は schemas のみで mobile 未使用のため影響なし。将来の `tauri android init` 時に再評価する。
- [Risk] `tauri build` の bundle 検証が重い → Mitigation: tasks の検証は `cargo build` + `tauri dev` smoke までを必須とし、フル bundle は任意 (手元環境依存) とする。
- [Trade-off] `backend/src/` と `frontend/src/` の同名衝突は残る。各所有ディレクトリ下の標準配置として追認する (現行判断を維持)。

## Migration Plan

1. repo 横断 grep で `src-tauri` / `crates/` 参照を全件列挙する (D4 の一覧と突合)。
2. `git mv src-tauri backend` → `git mv crates/takumi-vid-dl/src/* backend/src/` → `backend/Cargo.toml` 統合 → `use` 経路置換の順。途中各段で `cargo test` 緑。
3. 参照更新 (manifest/scripts/README/spec delta) → 検証はしご。
4. ロールバック: 移動コミット単位で revert。state 形式・API・wire 不変のためデータ移行なし。
5. デプロイ: 単一バイナリ差替えのみ。

## Open Questions

- なし。`cwd` 基準点の実測は本 change の hooks 変更がないため不要である (hooks は現状のまま動かさない)。
