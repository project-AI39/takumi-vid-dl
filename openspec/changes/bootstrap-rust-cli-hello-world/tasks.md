# Tasks

## 1. Cargo プロジェクトの作成

- [x] 1.1 ルートに `Cargo.toml` を追加し、package name `takumi-vid-dl`、version `0.1.0`、edition `2021`、依存なしを設定する。`cargo metadata --no-deps --format-version 1` が成功し、名前と edition が期待値であることを確認する。
- [x] 1.2 `src/main.rs` を追加し、引数なし起動で `Hello, world!` を改行付きで標準出力に出す。`cargo run --quiet` の出力が `Hello, world!` であることを確認する。
- [x] 1.3 `cargo build` を実行して `takumi-vid-dl` バイナリと `Cargo.lock` が生成されることを確認する。`target/debug/takumi-vid-dl` が存在し、`git status --short` に `Cargo.lock` が表示されること。

## 2. 振る舞いテスト

- [x] 2.1 `tests/hello_world.rs` を追加し、`env!("CARGO_BIN_EXE_takumi-vid-dl")` で生成済みバイナリを引数なし起動して、標準出力が `Hello, world!\n`、標準エラー出力が空、終了コードが 0 であることを検証する。`cargo test` が成功すること。
- [x] 2.2 `cargo test --quiet` を実行し、全テストが成功し、rustc / Cargo の warning が出ないことを確認する。

## 3. 統合確認

- [x] 3.1 `cargo build` と `cargo test` を連続実行し、`cli-foundation` の3 requirements が満たされることを確認する。両コマンドが終了コード 0 で、`cargo run --quiet` の出力が期待値と一致すること。
- [x] 3.2 `git status --short` と `git diff --check` を確認し、変更が `Cargo.toml`、`src/main.rs`、`tests/hello_world.rs`、`Cargo.lock` に限定され、空白エラーがないこと。

## Workflow follow-up

- レビュー後に `openspec verify` で実装を確認し、承認されてから change を archive して `cli-foundation` を main specs に反映する。
- push は明示的な依頼があるまで行わない。
