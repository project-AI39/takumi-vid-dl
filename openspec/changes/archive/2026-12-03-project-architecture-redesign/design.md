# Design

## Context

現状は `src-tauri/src/lib.rs` に workspace 解決の複写 5 件、`src/startup/stages.rs` に 150 行の match、`src/ui.rs` に render/write_dashboard 二重実装がある。制約: ASCII 追記行のみ、argv 順序不変・OsString 保持、`--` 前走査・設定ファイル不走査、単一 `target/`、Tauri 単一バイナリ、spec-driven (振舞い追加なし)。動機は proposal.md Why を参照。要件は `specs/*/spec.md` 3 件を参照。

## Goals / Non-Goals

**Goals:**

- FFI 境界 (Options→Run→Execution、Tauri `run_ytdlp`) を CLI と同一契約にする。
- workspace 解決・Stage 実行・行生成の複写を helper/純粋関数に寄せる。
- `State` キー型と `RuntimePaths` 定数を型安全にし、serde 互換を保つ。
- spec 3 件の乖離 (バイナリ名・起動条件・GUI 判定同一性) を実装で満たす。

**Non-Goals:**

- 新画面・新コマンド・新依存の追加はしない。
- `ProgressEvent/LogLine` の wire 形式変更はしない。
- Clean/DDD 等の層追加、trait の新設はしない。
- `archive/` 削除、`docs/yt-dlp_README` 方針決定は対象外 (案内板のみ)。

## Decisions

### D1. argv 判定の一本化: `DownloadRequest::from_argv(argv)`

- 採用: `cli::Args::parse_from` 相当の走査を `video::DownloadRequest::from_argv(Vec<OsString>) -> DownloadRequest` に移動し、`cli::Args` と Tauri `run_ytdlp` の両方から呼ぶ。`wants_*` の 3 フラグ生成を 1 箇所にする。
- 代替: Tauri 側に別走査を残す → 却下。同一規則の二重実装が今回のバグ原因。
- 代替: `cli::Args` を Tauri から直接使う → 却下。`cli::Args` は CLI 入力境界の名前であり、video 層の意味 (`DownloadRequest`) と混ざる。

### D2. argv 受渡しは配列のまま

- 採用: `App.svelte` の `optionsCommand: string` を `optionsArgv: string[]` に変えるか、最低でも `split(/\s+/)` を廃止し、Run が保持する配列を Execution へ渡す。引用符・日本語パス・`--` を保存。
- 代替: 簡易クォートパーサを書く → 却下。シェル再実装は OsString 保持の原則に反し、テスト負債になる。
- frontend の `commandPreview` 表示用文字列と実行用配列を分離する (表示は `join` 可、実行は配列)。

### D3. `resolve_workspace()` helper (Tauri 専用)

- 採用: `src-tauri/src/lib.rs` に `fn resolve_workspace() -> Result<Workspace>` を置き、`current_exe→parent→detect→discover` を集約。`fetch_ytdlp_help/load_templates/bootstrap/run_ytdlp/select_folder` はこれを呼ぶだけ。
- 代替: lib クレート側 (`infra::workspace`) に置く → 却下。`current_exe` 依存は Tauri/CLI の入口知識であり、infra を汚す。
- 読取専用コマンドの副作用 (mkdir) は今回は許容し、helper 内で変えない。別 change で検討。

### D4. `Stage::execute` の分割 (振舞い不変)

- 採用: `stages.rs` の match 腕を `runtime::{plan_step, verify_step, extract_step, install_step}` と `ytdlp::{fetch_step, install_step}` の小関数に移す。`stages.rs` は分岐表だけ残す。`PhaseRunner` は Stage 専用に縮小 (汎用 `Step/Context` をやめるか、残すなら文書化のみ)。
- 代替: trait 削除して `orchestrate` に inline → 却下。`run_phase` の fail-fast/Aborted 埋めは独立テスト価値がある。
- 代替: 現状維持 → 却下。次回 bootstrap 変更で肥大が再発する。

### D5. 行生成の純粋関数化

- 採用: `ui.rs` から `fn render_state(state: &ProgressState, started_at, finished_at) -> Vec<String>` を抜き出し、`render` と `write_dashboard` は共にこれを呼んで書出すだけにする。順序 (banner→PREFLIGHT→RUNTIME→COMMAND→LOG→RESULT→footer) の単一化。
- 代替: `write_dashboard` 削除 → 却下。golden test の基準であり、削除は検証力を落とす。

### D6. `State` キー型と定数整理 (serde 互換維持)

- 採用: `BTreeMap<Component, ComponentState>` に変え、`#[serde(from/into)]` 互換層で旧 `{"node":...}` JSON を読めるようにする。`RuntimePaths` の 8 定数を 4 (`NODE/FFMPEG/YTLDP/MANIFEST`) に削減し、asset 名は `layout` に寄せる。
- 代替: String のまま → 却下。typo が実行時まで検出できない構造的弱さが残る。
- マイグレーション不要 (旧 state ファイルは互換層で読める)。

### D7. spec 乖離の是正方針

- 採用: 実装に合わせ spec を修正 (単一バイナリ名、引数なし→GUI、GUI/CLI 同一判定)。TTY 条件は削除し、`gui-wizard` の非 TTY シナリオは廃止ではなく修正とする。`cli-foundation` の `cargo build` コマンドを正す。
- 代替: 実装を spec に合わせ TTY 判定を入れる → 却下。現 Tauri 運用 (引数なし→GUI) が定着し、TTY 判定は Windows GUI 起動で誤判定の恐れがある。

## Risks / Trade-offs

- [Risk] `State` キー型変更で旧 state が読めなくなる → Mitigation: 互換 `Deserialize` テストを追加し、旧 JSON 4 ファイルで round-trip 確認。
- [Risk] 配列受渡し変更で既存 GUI 導線が壊れる → Mitigation: `App.svelte` の型を `string[]` にし、`svelte-check` + `npm run build` を必須検証にする。
- [Risk] `Stage` 分割で保存タイミングがずれる → Mitigation: `save_async` 呼出し箇所を腕ごとに保ち、移動のみに留める。新規保存点は作らない。
- [Risk] 行生成共通化で golden 出力が変わる → Mitigation: `ui/tests.rs` の golden を先に固定し、差分ゼロを確認してから共通化する。
- [Trade-off] 読取専用コマンドの mkdir 副作用は残す。完全に消すには `discover` の分割が必要だが、今回の効果に見合わない。

## Migration Plan

1. P0 (FFI/判定) → P1 (helper/docs) → P2 (Stage/Output) → P3 (State/Paths) の順で適用。各段で `cargo fmt/test + npm build + svelte-check + openspec validate --strict` が緑。
2. ロールバック: 各タスクは振舞い不変の小単位とし、失敗時は該当コミットのみ revert。state 互換層があるため旧バイナリとの混在も可。
3. デプロイ: 単一バイナリ差替えのみ。`bootstrap-state.json` の移行作業なし。

## Open Questions

- なし。`--headers` 全文表示の spec 化要否と `archive/` 最終扱いは本 change の Non-Goals とし、別 change で扱う。
