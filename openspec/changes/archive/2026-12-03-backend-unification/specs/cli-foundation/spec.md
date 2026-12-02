# Spec Delta

## MODIFIED Requirements

### Requirement: CLI バイナリのビルド

リポジトリの Cargo ワークスペースから単一バイナリ `takumi-vid-dl-gui` をビルドできなければならない（SHALL）。ワークスペース root は virtual manifest とし、Rust は `backend/` 単一 package が所有する（Tauri バックエンドと Rust コアを統合）。`cargo build` (root) は workspace 全体をビルドし、成果物は単一 `target/` に出る。

#### Scenario: バイナリの生成

- **WHEN** `cargo build` を実行する
- **THEN** `takumi-vid-dl-gui` バイナリが生成され、実行可能である
