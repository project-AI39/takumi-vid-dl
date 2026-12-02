# cli-foundation Specification

## Purpose

ルートの Rust CLI がビルド可能であり、引数なしで起動したときに決まった出力と終了状態を返す基本契約を提供する。この capability は後続の CLI 機能を追加するための土台となる。

## Requirements

### Requirement: CLI バイナリのビルド

リポジトリの Cargo ワークスペースから単一バイナリ `takumi-vid-dl-gui` をビルドできなければならない（SHALL）。ワークスペース root は virtual manifest とし、Rust コアは `crates/takumi-vid-dl`、Tauri バックエンドは `src-tauri` が所有する。`cargo build` (root) は workspace 全体をビルドし、成果物は単一 `target/` に出る。

#### Scenario: バイナリの生成

- **WHEN** `cargo build` を実行する
- **THEN** `takumi-vid-dl-gui` バイナリが生成され、実行可能である

### Requirement: 引数なし起動時の終了状態

引数なしで起動した CLI は、bootstrap が成功した場合に終了コード 0 で終了し、失敗した場合は非ゼロで終了しなければならない（SHALL）。エラー内容は標準エラー出力または ASCII 追記行の失敗行として表示する。端末モードを変更してはならない（SHALL NOT）。

#### Scenario: 正常終了

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 終了コードが 0 である

#### Scenario: 失敗終了

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 終了コードが非ゼロで、失敗内容が ASCII 追記行に表示される

#### Scenario: フル画面 UI での失敗表示

- **WHEN** stdout が端末で bootstrap が失敗する
- **THEN** フル画面 UI は起動せず、ASCII 追記行に失敗内容が表示されたまま端末状態を変更せずに非ゼロで終了する

### Requirement: 引数なし起動時の bootstrap 実行

引数なしで起動した場合は GUI モード (Tauri) で bootstrap およびバージョン確認を実行しなければならない（SHALL）。引数ありで起動した場合は CLI モードで同じ bootstrap とバージョン確認を ASCII 追記行として実行しなければならない（SHALL）。いずれもフル画面 UI、alternate screen、raw mode は使用してはならない（SHALL NOT）。

#### Scenario: 既定起動

- **WHEN** 引数なしで起動する
- **THEN** Tauri ウィンドウが開き、bootstrap とバージョン確認が GUI 進捗として実行される

#### Scenario: TTY での既定起動

- **WHEN** 引数なしで stdout が端末の状態で CLI を起動する
- **THEN** フル画面 UI ではなく、GUI ウィンドウで bootstrap が実行される

#### Scenario: 引数あり起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** GUI は開かず、bootstrap とバージョン確認が ASCII 追記行として実行される
