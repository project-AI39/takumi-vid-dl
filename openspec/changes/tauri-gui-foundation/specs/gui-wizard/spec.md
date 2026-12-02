# Spec Delta

## Purpose

引数なし起動時に Tauri 2 ウィンドウで表示する対話 GUI の契約。CLI/ASCII ルートは不変のまま、引数なし起動のみが GUI を開く。Rust コア (core/startup/video/infra) を共有し、Tauri command + Channel で進捗とログをストリームする。

## ADDED Requirements

### Requirement: 引数なし起動での GUI 起動

引数がなく、かつ stdout が端末である場合、システムは Tauri 2 ウィンドウを開いて GUI を表示しなければならない (SHALL)。引数がある場合、または stdout が端末でない場合は GUI を開いてはならない (SHALL NOT)。GUI モードでも bootstrap とバージョン確認を実行しなければならない (SHALL)。bootstrap が失敗した場合はウィンドウを閉じて非ゼロで終了しなければならない (SHALL)。

#### Scenario: TTY での起動

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** Tauri ウィンドウが開き、GUI が表示される

#### Scenario: 引数ありでの起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** GUI は開かず、既存の pass-through 実行が行われる

#### Scenario: 非 TTY での起動

- **WHEN** stdout がパイプまたはリダイレクト先である
- **THEN** GUI は開かず、既存の行出力が行われる

#### Scenario: bootstrap 失敗

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** ウィンドウが閉じ、CLI は非ゼロで終了する

### Requirement: Tauri コマンドの提供

Tauri バックエンドは `bootstrap` と `run_ytdlp` の 2 つのコマンドを提供しなければならない (SHALL)。`bootstrap` は `startup::run` を実行し、進捗を `Channel<ProgressEvent>` でストリームしなければならない (SHALL)。`run_ytdlp` は `video::execute` を実行し、ログ行を `Channel<LogLine>` でストリームしなければならない (SHALL)。

#### Scenario: bootstrap コマンド

- **WHEN** フロントエンドが `bootstrap` を invoke する
- **THEN** Rust コアが bootstrap を実行し、各段階の進捗が Channel 経由でフロントエンドに届く

#### Scenario: run_ytdlp コマンド

- **WHEN** フロントエンドが `run_ytdlp` を invoke する
- **THEN** yt-dlp が実行され、stdout/stderr の各行が Channel 経由でフロントエンドに届く

### Requirement: Rust コアの共有

Tauri バックエンドは `takumi-vid-dl` ライブラリの `core` / `startup` / `video` / `infra` モジュールを直接使用しなければならない (SHALL)。CLI と GUI で同一の bootstrap / download ロジックを共有しなければならない (SHALL)。

#### Scenario: 共有ロジック

- **WHEN** GUI で bootstrap を実行する
- **THEN** CLI と同じ `startup::run` が呼ばれ、同一の段階・検証・配置が行われる

### Requirement: フロントエンドの技術スタック

フロントエンドは Svelte 5 + Vite + Tailwind CSS 4 + shadcn-svelte で構築しなければならない (SHALL)。アイコンは Lucide (`@lucide/svelte`) を使用しなければならない (SHALL)。UI コンポーネントは shadcn-svelte (Bits UI ベース) を使用しなければならない (SHALL)。

#### Scenario: 技術スタック

- **WHEN** フロントエンドがビルドされる
- **THEN** Svelte 5 / Vite / Tailwind 4 / shadcn-svelte が使用される

### Requirement: Phase 1 Foundation のスコープ

Phase 1 では Tauri ウィンドウが開き、空の Svelte ページが表示され、`bootstrap` コマンドが 1 回成功することを確認する (SHALL)。5 画面フル (Options/Run 等) は後続 change で実装する (SHALL NOT in Phase 1)。

#### Scenario: Foundation smoke test

- **WHEN** `cargo tauri dev` を実行する
- **THEN** Tauri ウィンドウが開き、Svelte ページが表示され、bootstrap が完了する