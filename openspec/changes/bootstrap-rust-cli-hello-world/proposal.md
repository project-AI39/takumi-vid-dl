# Proposal

## Why

旧 Tauri GUI は archive に退避済みで、現行リポジトリには実行可能な CLI が存在しない。今後 yt-dlp と runtime を利用する CLI / TUI を接続する前に、ビルド・実行・テストができる最小の Rust バイナリをルートに用意する必要がある。

## What Changes

- リポジトリルートに Rust のバイナリクレート `takumi-vid-dl` を追加する。
- 引数なしで起動したとき、標準出力に `Hello, world!` を改行付きで表示し、終了コード 0 で終了する。
- 標準エラー出力には何も出力しない。
- 外部クレートに依存せず、Rust 標準ライブラリだけで実装する。
- 生成されたバイナリを実行して標準出力と終了コードを確認するテストを追加する。
- 旧 GUI の `archive/` と runtime 関連 spec には変更を加えない。

## Capabilities

### New Capabilities

- `cli-foundation`: ルートの Rust CLI バイナリがビルド可能で、引数なし起動時に決まった出力と終了コードを返すという基本契約を保持する。

### Modified Capabilities

なし。

## Impact

- 新規ファイル: `Cargo.toml`、`src/main.rs`、`tests/hello_world.rs`
- 既存の `.gitignore` は `target/` を除外済みのため変更不要。
- Rust 1.100 / Cargo 1.100 を利用する。edition は archive の既存クレートに合わせて 2021 とする。
- 依存クレート、CLI 引数パーサー、yt-dlp 連携、runtime ダウンロード、TUI は本次の対象外。
