# Spec Delta

## Purpose

Tauri 2 GUI の Options ページ (コマンドビルダー) の挙動を規定する。yt-dlp のオプション一覧とテンプレート一覧からコマンドを組み立て、実行へ進める。

## ADDED Requirements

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

Options ページは、← ボタンで前画面へ戻り、→ ボタンで次画面へ進まなければならない (SHALL)。bootstrap が未完了の間はボタンを無効化しなければならない (SHALL)。

#### Scenario: 戻る

- **WHEN** ← ボタンを押す
- **THEN** 前画面へ遷移する

#### Scenario: 次へ

- **WHEN** → ボタンを押す
- **THEN** 次画面へ遷移する

#### Scenario: bootstrap 未完了

- **WHEN** bootstrap が未完了である
- **THEN** 戻る/次へボタンは無効化される