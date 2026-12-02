# Design

## Context

See proposal.md Why. Current state (verified read-only this session): root is a virtual manifest (`members = ["crates/*", "src-tauri"]`); Rust core lives in `crates/takumi-vid-dl` (edition 2024, single lock, single `target/`); Tauri shell owns entry + 6 commands (5 via `resolve_workspace()`); frontend owns 4 screens with array-based argv handoff. Constraints: no behavior/API/wire/state change; `openspec validate --all --strict` 6 passed; push only on explicit request.

## Goals / Non-Goals

**Goals:**

- 目標アーキテクチャを現行構成のまま確定し (7.2)、以後は逸脱の検出に使う。
- 残存する構造重複 4 件を単一箇所に集約する (P1/P3/P4/P6)。
- 検証順序を仕様の前提確認に合わせる。副作用自体は変えない。

**Non-Goals:**

- 改名・移動・層追加・trait 新設は行わない。`src` 三重衝突は各所有ディレクトリ下の標準配置として追認する。
- `cli::Args` と `DownloadRequest` の型統合は行わない。`archive/`・`docs/yt-dlp_README.md` は触らない。
- TS 手写し型の生成化は行わない (`svelte-check` 必須化で足りる)。

## Decisions

### D1. 目標アーキテクチャ: 現行維持 + 4点集約 (7.2)

根本案 (全面レイヤ化、モジュール再分割、`crates` 細分化) と比較し、いずれも費用対効果で棄却した。理由は規模 (Rust 35 files 程度 + Svelte 5面) に対して抽象が増えるだけで変更の局在化に寄与しないため。

```
repo/ (virtual manifest + npm orchestrator)
  crates/takumi-vid-dl/  Rustコア (lib名 takumi_vid_dl 不変)
    core/ infra/ startup/ video/ ui/ (+ app/cli/phase)
  src-tauri/             薄シェル (main分岐 + lib集約 + 6 commands)
  frontend/              Svelte 5 ウィザード (4 screens, argv配列受渡し)
  openspec/specs/        6 capabilities (要求文不変)
```

- モジュール構成・各役割と境界・依存方向・連携方法: 現行のまま (explore の機能-責任対応表を目標定義として引き継ぐ)。依存は一方向 (`src-tauri` → lib、`frontend` ⇄ `src-tauri` は Tauri invoke/emit、`infra` が writer を持たない)。循環依存なし。
- ファイル・ディレクトリ構成 (7.4): 現行のまま。新設・移動・削除は本 change の5ファイル編集のみで、配置変更はない。各ファイルの役割と所属モジュールは現行どおり。
- クラス・関数・インターフェース方針 (7.3): 呼出側と受側の責任明確化を優先し、引数削減自体は目的にしない。`From` 畳みは変換責務の集約であり、新規抽象の導入ではない。`ProgressEvent` の両相混在は維持し、新規 event 追加時は相の明記だけ守る。

### D2. `download_request` の手書 copy を `From` に畳む

- 採用: `impl From<cli::Args> for video::DownloadRequest` を追加し、`app::download_request` は空判定 + `Request::from(args)` のみにする。判定規則 (`from_argv`) には触らない。
- 代替: 型統合 (Args 廃止) → 却下。CLI 入力境界と video 実行入力は意味が異なり、統合は責務を混ぜる。
- 代替: 現状維持 → 却下。field 追加時の3箇所直しが残る。

### D3. Copyright 除去は `result.rs` 側に一本化

- 採用: `startup::result_rows` 側の `split_once(" Copyright")` を除去して素通しにし、表示時の `display_value()` のみ残す。golden テスト (`write_dashboard_matches_render_for_completed_state`) が表示不変を担保する。
- 代替: `display_value` 側を消す → 却下。`display_value` は単体テスト済みの公開規則であり、残す方が安全。
- 代替: 両方残す → 却下。二重防御は無害だが規則の所在が2箇所のままになる。

### D4. 死コード削除 (`greet`, `navMsg`)

- 採用: `greet` は Tauri `invoke_handler!` のリストごと削除 (フロント参照ゼロを grep で確認済み)。`Run.svelte` の `navMsg` 宣言を削除 (宣言のみを確認済み)。
- 代替: 残置 → 却下。command 面が spec 記載とずれる。
- 注意: wire 互換への影響なし (誰も呼ばないため)。

### D5. `discover` 内の検証順序のみ前出し

- 採用: asset 名空検査 (`ensure!` 群) を mkdir/probe/migrate より前に移す。副作用の有無自体は変えない。
- 代替: 完全分離 (検証専用関数 + 副作用関数の分割) → 却下。現規模では関数分割の利益より見通しの維持を優先する。
- 代替: 現状維持 → 却下。読取系 command の意図しない mkdir が残る。

## Risks / Trade-offs

- [Risk] `From` 畳みで既存テストの期待とずれる → Mitigation: `cargo test -p takumi-vid-dl` 全緑を完了条件にする (振舞い不変のためテスト変更は不要のはず)。
- [Risk] Copyright 片寄せで表示が変わる → Mitigation: `cargo test ui::` の golden 差分ゼロを完了条件にする。
- [Risk] `greet` 削除後に未知の呼出しが発覚する → Mitigation: Plan 冒頭で grep 確認済み (0件)。apply 時にも tasks が再確認を含む。
- [Trade-off] `src` 名三重・`BootstrapArtifacts` の Option 袋・将来の拡張点は残す。いずれも現時点では無害であり、手を付けないことが費用対効果で優る。

## Migration Plan

1. `greet`/`navMsg` 利用再確認 (grep) → 2. `From` 畳み → 3. Copyright 片寄せ → 4. `discover` 順序入替、の順。途中各段で `cargo test` 緑。
2. ロールバック: 各タスクは振舞い不変の小単位とし、失敗時は該当コミットのみ revert。state 形式・API 不変のためデータ移行なし。
3. デプロイ: 単一バイナリ差替えのみ。
4. `architecture-consolidation` (in-progress, 0/6, 同範囲) は本 change の archive 時に破棄する。両立させない。

## Open Questions

- なし。本 change の判断に影響する未確認事項は探索で解消済み (`greet`/`navMsg` は grep 確定、Copyright 二重は実測確定)。
