# Spec Delta

## MODIFIED Requirements

### Requirement: 引数なし起動時の終了状態

引数なしで起動した CLI は、bootstrap が成功した場合に終了コード 0 で終了し、失敗した場合は非ゼロで終了しなければならない（SHALL）。エラー内容は標準エラー出力、進捗画面、またはフル画面 UI に表示する。

#### Scenario: 正常終了

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 終了コードが 0 である

#### Scenario: 失敗終了

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 終了コードが非ゼロで、失敗内容が表示される

#### Scenario: フル画面 UI での失敗表示

- **WHEN** stdout が端末で bootstrap が失敗する
- **THEN** フル画面 UI に失敗内容が表示され、端末状態が復元された後に非ゼロで終了する

### Requirement: 引数なし起動時の bootstrap 実行

引数なしで起動した CLI は、固定文字列を出力する代わりに、runtime と yt-dlp の bootstrap およびバージョン確認を実行しなければならない（SHALL）。stdout が端末の場合は、フル画面 UI を起動し、その表示中に bootstrap とバージョン確認を実行しなければならない（SHALL）。

#### Scenario: 既定起動

- **WHEN** 引数なしで CLI を起動する
- **THEN** Hello world は出力されず、bootstrap とバージョン確認が実行される

#### Scenario: TTY での既定起動

- **WHEN** 引数なしで stdout が端末の状態で CLI を起動する
- **THEN** フル画面 UI が起動し、bootstrap とバージョン確認が実行される
