# Proposal

## Why

Explore 調査で、GUI 経路に実行時破壊 3 件 (`Options.svelte insertTemplate` 未定義、`run_ytdlp` の `wants_*=true` 固定、`optionsCommand.split(/\s+/)` による引用符破壊) と、Tauri コマンド 5 箇所の workspace 解決複写、`Stage::execute` 150 行肥大、`Output::render/write_dashboard` 二重実装、spec と実装の乖離 (バイナリ名・GUI 起動条件・ビルドコマンド) が確認された。放置すると Options 画面の主機能が動作せず、CLI/GUI 間で同一 argv 契約が崩れ、変更の波及範囲が広がり続ける。今、振舞いを変えずに境界を締め直す必要がある。

## What Changes

- GUI FFI 境界の修正: `insertTemplate` 未定義の解消・死コード (`closeAndInsert`、ダミー 1000 件、`navMsg` デバッグ) の整理、`bootstrapDone` ゲート復活、argv を文字列結合→配列受渡しに変更。
- Tauri `run_ytdlp` のデフォルト注入判定を `cli::Args::parse_from` 相当に統一 (`--` 前走査、`wants_js/ffmpeg/encoding`)。
- Tauri 5 コマンドの `current_exe→detect→discover` 複写を `resolve_workspace()` 1 関数に集約。読取専用コマンドで不要な副作用を作らない。
- `Stage::execute` の match 肥大を `runtime::step` / `ytdlp::step` 単位に分割。`PhaseRunner` 汎化を縮小または Stage 専用化。
- `Output::render` と `write_dashboard` の順序実装を純粋な行生成関数に共通化。
- `State` の `BTreeMap<String,_>` を `BTreeMap<Component,_>` 化 (serde 互換維持)、`RuntimePaths` 重複定数・asset 知識分散の整理。
- spec と実装の乖離是正: 単一バイナリ名 `takumi-vid-dl-gui`、GUI 起動条件 (引数なし→GUI)、ビルドコマンドの記載是正。外部振舞いの追加はない。
- `tauri-dev.log` の gitignore、`archive/` 案内板、`--headers` 全文表示の spec/README 整理 (ドキュメントのみ)。

## Capabilities

### New Capabilities

- なし (新規の永続的振舞いは導入しない。内部構造の再設計と既存仕様への適合が目的)。

### Modified Capabilities

- `cli-foundation`: 単一バイナリ名 (`takumi-vid-dl-gui`) と `cargo build` 成果物の是正。起動条件の記述を実装 (引数なし→GUI/引数あり→CLI) に合わせる。
- `gui-wizard`: Options テンプレート確定、bootstrap 未完了ゲート、argv 配列受渡し、Tauri コマンド共有ロジックの契約明確化。既存 Requirement の実装適合であり、新規画面は追加しない。
- `video-download`: GUI 経路のランタイム既定値注入 (`--js-runtimes/--ffmpeg-location/--encoding` の `--` 前走査・設定ファイル不走査) を CLI と同一にする。実行 argv 不変・マスク表示のみの契約は維持。

## Impact

- 影響コード: `src-tauri/src/lib.rs`、`src-tauri/src/main.rs`、`frontend/src/Options.svelte`、`Run.svelte`、`App.svelte`、`Execution.svelte`、`src/app.rs`、`src/startup/stages.rs`、`src/startup/context.rs`、`src/ui.rs`、`src/core/state.rs`、`src/core/layout.rs`、`src/infra/workspace.rs`、`src/video.rs`、`src/cli.rs`、`README.md`、spec 3 件の delta。
- API: Tauri `run_ytdlp(argv: string[])` の契約を明確化 (文字列結合の廃止)。`ProgressEvent/LogLine` の wire 形式は変更しない。
- 依存: 新規クレート・新規 npm 依存なし。`svelte-check` の CI/手動実行を追加するのみ。
- 互換性: CLI の argv 順序不変・OsString 保持・ASCII 追記行形式・state ファイル形式は維持。state の map キー型変更は serde 互換を保つ。
