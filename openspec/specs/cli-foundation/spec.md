# cli-foundation Specification

## Purpose

ルートの Rust CLI がビルド可能であり、引数なしで起動したときに決まった出力と終了状態を返す基本契約を提供する。この capability は後続の CLI 機能を追加するための土台となる。

## Requirements

### Requirement: CLI バイナリのビルド

リポジトリルートの Cargo プロジェクトから `takumi-vid-dl` という名前の実行可能バイナリをビルドできなければならない（SHALL）。

#### Scenario: バイナリの生成

- **WHEN** `cargo build` を実行する
- **THEN** `takumi-vid-dl` バイナリが生成され、実行可能である

### Requirement: 引数なし起動時の標準出力

引数なしで起動した CLI は、標準出力に `Hello, world!` を改行付きで出力しなければならない（SHALL）。

#### Scenario: 引数なし起動

- **WHEN** 引数なしで CLI を起動する
- **THEN** 標準出力が `Hello, world!\n` と一致する

### Requirement: 引数なし起動時の終了状態

引数なしで起動した CLI は、標準エラー出力を出力せず、終了コード 0 で終了しなければならない（SHALL）。

#### Scenario: 正常終了

- **WHEN** 引数なしで CLI を起動する
- **THEN** 標準エラー出力が空で、終了コードが 0 である
