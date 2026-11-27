# Spec Delta

## REMOVED Requirements

### Requirement: 引数なし起動時の標準出力

**Reason**: 既定起動が bootstrap 処理へ置き換えられ、固定の `Hello, world!` 出力は不要になった。
**Migration**: 起動後の状態は進捗画面とバージョン確認結果として表示される。

## MODIFIED Requirements

### Requirement: 引数なし起動時の終了状態

引数なしで起動した CLI は、bootstrap が成功した場合に終了コード 0 で終了し、失敗した場合は非ゼロで終了しなければならない（SHALL）。エラー内容は標準エラー出力または進捗画面に表示する。

#### Scenario: 正常終了

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 終了コードが 0 である

#### Scenario: 失敗終了

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 終了コードが非ゼロで、失敗内容が表示される

## ADDED Requirements

### Requirement: 引数なし起動時の bootstrap 実行

引数なしで起動した CLI は、固定文字列を出力する代わりに、runtime と yt-dlp の bootstrap およびバージョン確認を実行しなければならない（SHALL）。

#### Scenario: 既定起動

- **WHEN** 引数なしで CLI を起動する
- **THEN** Hello world は出力されず、bootstrap とバージョン確認が実行される
