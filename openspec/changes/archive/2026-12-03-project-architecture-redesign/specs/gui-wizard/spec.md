# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
