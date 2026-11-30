# Spec Delta

## MODIFIED Requirements

### Requirement: 引数なし TTY でのフル画面起動

引数の有無と stdout の TTY に関わらず、システムはフル画面 UI を起動してはならない（SHALL NOT）。代わりに追記行 ASCII 表示を使用しなければならない（SHALL）。フル画面 UI のコードはコメントアウトで残置し、復元可能とする。

#### Scenario: TTY での起動

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** フル画面 UI は表示されず、追記行 ASCII 表示が行われる

#### Scenario: 引数ありでの起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** フル画面 UI は表示されず、追記行 ASCII 表示が行われる

#### Scenario: 非 TTY での起動

- **WHEN** stdout がパイプまたはリダイレクト先である
- **THEN** フル画面 UI は表示されず、追記行 ASCII 表示が行われる
