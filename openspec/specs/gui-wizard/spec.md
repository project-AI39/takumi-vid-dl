# gui-wizard Specification

## Purpose

引数なし起動時に Tauri 2 ウィンドウで表示する対話 GUI の契約。CLI/ASCII ルートは不変のまま、引数なし起動のみが GUI を開く。Rust コア (core/startup/video/infra) を共有し、Tauri command + Channel で進捗とログをストリームする。

## Requirements

### Requirement: 引数なし起動での GUI 起動

引数がない場合、システムは Tauri 2 ウィンドウを開いて GUI を表示しなければならない (SHALL)。引数がある場合は GUI を開いてはならない (SHALL NOT)。TTY の有無は起動モードの判定に使わない。GUI モードでも bootstrap とバージョン確認を実行しなければならない (SHALL)。bootstrap が失敗した場合は失敗内容を表示し、次画面への遷移を許可してはならない (SHALL NOT)。

#### Scenario: TTY での起動

- **WHEN** 引数なしで起動する
- **THEN** Tauri ウィンドウが開き、GUI が表示される

#### Scenario: 引数ありでの起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** GUI は開かず、既存の pass-through 実行が行われる

#### Scenario: 非 TTY での起動

- **WHEN** 引数なしで stdout がパイプまたはリダイレクト先の状態で起動する
- **THEN** TTY の有無を問わず Tauri ウィンドウが開き、GUI が表示される

#### Scenario: bootstrap 失敗

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 失敗内容が表示され、Options への自動遷移は行われない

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

### Requirement: Options ページの表示

Tauri GUI は Options ページを表示しなければならない (SHALL)。ページには複数行のコマンド入力欄と、オプション一覧を開くボタン、テンプレート一覧を開くボタン、戻るボタン、次に進むボタンを含まなければならない (SHALL)。

#### Scenario: 基本表示

- **WHEN** Options ページが表示される
- **THEN** コマンド入力欄と 4 つのボタン (☰ / ⧉ / ← / →) が表示される

#### Scenario: コマンド編集

- **WHEN** ユーザーが入力欄に文字を入力する
- **THEN** 入力欄の内容が更新される

### Requirement: yt-dlp オプション一覧の取得と表示

Options ページは、bootstrap 済みの yt-dlp へ `--help` を実行してオプション一覧を取得しなければならない (SHALL)。各項目は長いオプション名、メタ変数、説明を含まなければならない (SHALL)。取得失敗時は空の一覧で表示を続けなければならない (SHALL)。

#### Scenario: 取得成功

- **WHEN** Options ページが初期化される
- **THEN** yt-dlp --help が実行され、オプション項目と説明が表示される

#### Scenario: 取得失敗

- **WHEN** --help の実行またはパースが失敗する
- **THEN** 空の一覧で画面が表示され、入力欄は利用できる

### Requirement: オプションの挿入

オプション一覧から選択した項目は、コマンド入力欄へフラグとメタ変数のプレースホルダを挿入しなければならない (SHALL)。プレースホルダは選択状態とし、直後の文字入力で置換できなければならない (SHALL)。メタ変数が無いオプションはフラグだけを挿入しなければならない (SHALL)。

#### Scenario: 値が必要なオプション

- **WHEN** `--format FORMAT` を選択して確定する
- **THEN** `--format <FORMAT>` が入力欄へ追加され、`<FORMAT>` が選択される

#### Scenario: 値が不要なオプション

- **WHEN** `--extract-audio` を選択して確定する
- **THEN** `--extract-audio` だけが入力欄へ追加される

### Requirement: テンプレート一覧

Options ページは、`app_root/templates.txt` からテンプレート一覧を読み込まなければならない (SHALL)。ファイルが存在しない場合は空の一覧で表示を続けなければならない (SHALL)。1 行 1 テンプレートとし、`#` で始まる行と空行はスキップしなければならない (SHALL)。

#### Scenario: テンプレート表示

- **WHEN** ⧉ ボタンを押す
- **THEN** テンプレート一覧ポップアップが開き、templates.txt の内容が表示される

#### Scenario: ファイル不存在

- **WHEN** templates.txt が存在しない
- **THEN** 空の一覧でポップアップが表示される

### Requirement: テンプレートの確定

テンプレート一覧から選択した項目のテキストをコマンド入力欄へ追記し、ポップアップを閉じなければならない (SHALL)。

#### Scenario: 確定

- **WHEN** テンプレートの確定ボタンを押す
- **THEN** そのテキストがコマンド入力欄へ追記され、ポップアップが閉じる

### Requirement: ナビゲーション

Options ページは、→ ボタンで次画面へ進まなければならない (SHALL)。bootstrap が未完了の間はボタンを無効化しなければならない (SHALL)。Options ページには戻るボタンを表示してはならない (SHALL NOT)。Options ページには "再チェック" ボタンを表示してはならない (SHALL NOT)。Execution ページには戻るボタンを表示してはならない (SHALL NOT)。

#### Scenario: 戻る
- **WHEN** ← ボタンを押す
- **THEN** 前画面へ遷移する

#### Scenario: 次へ
- **WHEN** → ボタンを押す
- **THEN** 次画面へ遷移する

#### Scenario: bootstrap 未完了
- **WHEN** bootstrap が未完了である
- **THEN** 戻る/次へボタンは無効化される

#### Scenario: Execution 画面にバックボタンなし
- **WHEN** Execution ページが表示される
- **THEN** 戻るボタンは表示されない

#### Scenario: 再チェック
- **WHEN** "再チェック" ボタンを押す
- **THEN** Bootstrap 画面に遷移し、bootstrap が再実行される

### Requirement: GUI の argv 受渡し

Options で組み立てたコマンドは文字列結合して再分割してはならず (SHALL NOT)、argv 配列として Run→Execution へ受け渡さなければならない (SHALL)。引用符・日本語パス・`--` 以降のトークンは分割・正規化せず保持しなければならない (SHALL)。`run_ytdlp` は受け取った配列をそのまま `video::execute` へ渡さなければならない (SHALL)。

#### Scenario: 引用符付きパスの保持

- **WHEN** 出力先に空白を含むパスを指定して実行する
- **THEN** そのパスは 1 トークンとして yt-dlp へ渡される

#### Scenario: 再分割の禁止

- **WHEN** Options のコマンドが Execution へ渡される
- **THEN** 空白での `split` による再分割は行われない

### Requirement: テンプレート確定の動作保証

テンプレート一覧の確定ボタンは未定義関数を参照してはならず (SHALL NOT)、選択したテキストをコマンド入力欄へ追記してポップアップを閉じなければならない (SHALL)。テンプレート読み込み失敗時も入力欄は利用できなければならない (SHALL)。

#### Scenario: 確定ボタンの動作

- **WHEN** テンプレートの確定ボタンを押す
- **THEN** そのテキストがコマンド入力欄へ追記され、ポップアップが閉じる

#### Scenario: 死コードの排除

- **WHEN** Options ページを表示する
- **THEN** ダミーの連番テンプレートやデバッグ表示は表示されない

### Requirement: Run 画面の state 保持

Run ページの URL 入力と出力フォルダは、画面遷移後も保持されなければならない (SHALL)。戻る/進むで Run ページに戻ったとき、入力内容は維持されなければならない (SHALL)。

#### Scenario: state 保持
- **WHEN** Run ページから Options に戻り、再度 Run に進む
- **THEN** URL 入力と出力フォルダは維持される

### Requirement: Bootstrap 画面の SPA 化

Bootstrap ページは画面内に全て収まり、ページ全体のスクロールが発生してはならない (SHALL NOT)。"次へ" ボタンは常に画面内に表示されなければならない (SHALL)。

#### Scenario: 画面内収容
- **WHEN** Bootstrap ページが表示される
- **THEN** ページ全体のスクロールバーは表示されない

#### Scenario: 次へボタン表示
- **WHEN** Bootstrap ページが表示される
- **THEN** "次へ" ボタンが画面内に表示される
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-layout-fix\specs\gui-wizard\spec.md

### Requirement: Execution 画面のスクロール操作

Execution ページの "最初に戻る" ボタンは、ログの先頭にスクロールしなければならない (SHALL)。

#### Scenario: 先頭に戻る
- **WHEN** "最初に戻る" ボタンを押す
- **THEN** ログの先頭にスクロールする
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-navigation-and-layout-fix\specs\gui-wizard\spec.md

### Requirement: bootstrap 再実行防止

Bootstrap は一度だけ実行されなければならない (SHALL)。画面遷移で Bootstrap コンポーネントが再マウントされても、bootstrap は再実行してはならない (SHALL NOT)。再実行は "再チェック" ボタンでのみ行う (SHALL)。

#### Scenario: 初回実行
- **WHEN** Bootstrap ページが初回表示される
- **THEN** bootstrap が実行される

#### Scenario: 画面遷移後
- **WHEN** Bootstrap ページから Options に遷移し、再度 Bootstrap に戻る
- **THEN** bootstrap は再実行されない

#### Scenario: 再チェック
- **WHEN** "再チェック" ボタンを押す
- **THEN** bootstrap が再実行される

### Requirement: Execution 画面のコマンド画面に戻る

Execution ページの "最初に戻る" ボタンは、コマンド画面（Options 画面）に戻らなければならない (SHALL)。

#### Scenario: コマンド画面に戻る
- **WHEN** "コマンド画面に戻る" ボタンを押す
- **THEN** Options 画面に遷移する

### Requirement: Bootstrap の次へボタン

Bootstrap ページには "次へ" ボタンを表示しなければならない (SHALL)。bootstrap が完了するまでボタンを無効化しなければならない (SHALL)。自動遷移は行わない (SHALL NOT)。

#### Scenario: 次へボタン表示
- **WHEN** Bootstrap ページが表示される
- **THEN** "次へ" ボタンが表示される

#### Scenario: bootstrap 未完了
- **WHEN** bootstrap が未完了である
- **THEN** "次へ" ボタンは無効化される

#### Scenario: 次へ遷移
- **WHEN** bootstrap が完了し、"次へ" ボタンを押す
- **THEN** Options 画面に遷移する

### Requirement: Bootstrap の演出削除

Bootstrap ページには confetti、fade-in、staggered animation 等の演出を表示してはならない (SHALL NOT)。

#### Scenario: 演出なし
- **WHEN** Bootstrap ページが表示される
- **THEN** confetti、fade-in、staggered animation は表示されない
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-flow-and-scroll-fix\specs\gui-wizard\spec.md
