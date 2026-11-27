# Design

## Context

リポジトリルートには Cargo プロジェクトが存在しない。旧 Tauri GUI は `archive/src-tauri/` にあり、package name は `takumi-vid-dl`、edition は 2021 である。`.gitignore` はすでに `target/` を除外している。ローカルには Rust 1.100.0 と Cargo 1.100.0 が利用可能である。動機と範囲は `proposal.md`、振る舞いは `specs/cli-foundation/spec.md` を参照する。

## Goals / Non-Goals

**Goals:**

- ルートから `cargo build` と `cargo test` が成功する最小の Rust バイナリを用意する。
- 引数なし起動の標準出力、標準エラー出力、終了コードを spec どおりに固定する。
- 外部クレートなしでビルドできる構成にする。

**Non-Goals:**

- CLI 引数パーサーやサブコマンドの導入。
- yt-dlp、runtime ZIP、ダウンロード処理との接続。
- TUI の追加。
- `archive/` 内の旧 GUI コードの変更。

## Decisions

### 1. ルートに単一のバイナリクレートを置く

リポジトリルートに `Cargo.toml` と `src/main.rs` を追加し、バイナリ名を `takumi-vid-dl` にする。

代替案は `cli/` などのサブディレクトリに分ける方法と `archive/src-tauri/` を再利用する方法だった。前者は今回の最小構成では階層が増えるだけ、後者は archive を履歴として保つ方針と矛盾するため不採用。

### 2. 依存クレートを追加しない

`println!` と `std` だけで出力を実装し、`[dependencies]` は空にする。

代替案は `clap` などの引数パーサーを最初から入れる方法だった。今回は引数を扱わず、依存追加がビルドと監査のコストを増やすため不採用。

### 3. edition は 2021 にする

archive の既存クレートと同じ edition 2021 を採用する。2024 も利用可能だが、今回の目的とは無関係な差を増やさないため、既存設定に合わせる。

### 4. 検証はバイナリ実行の integration test で行う

`tests/hello_world.rs` から `env!("CARGO_BIN_EXE_takumi-vid-dl")` で生成済みバイナリを起動し、標準出力・標準エラー出力・終了コードを検証する。

代替案は `main` から出力処理を関数に切り出して unit test する方法だった。その場合、実際にビルドされたバイナリの起動結果を確認できないため不採用。

## Risks / Trade-offs

- [出力の改行が環境で変わる] → `println!` は LF を出力するため、Windows でも同じ期待値で検証する。
- [将来の引数追加で no-arg 契約が変わる] → その場合、新しい OpenSpec change で `cli-foundation` の requirement を更新する。
- [依存追加時に Cargo.lock が変わる] → 今回は依存がないためロックファイルは最小限で、変更理由は commit で説明する。

## Migration Plan

データ移行は不要。実装はルートへのファイル追加のみで、`cargo test` が成功することを確認する。取り消す場合は追加した `Cargo.toml`、`src/main.rs`、`tests/hello_world.rs`、`Cargo.lock` を削除する。
