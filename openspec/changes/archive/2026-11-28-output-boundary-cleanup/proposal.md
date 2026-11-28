# Proposal

前提: `video-download` が archive 済みで、5 spec / 32 requirements が valid。ダウンロードは実装済みだが、責務境界に2つの歪みが残っている。

## Why

`infra/process.rs` が yt-dlp の出力を直接 `println!` / `eprintln!` しており、端末出力の責務が infra 層に漏れている。また `video.rs` が `cli::ytdlp_argv` を参照しており、argv 構築というダウンロードのドメイン知識が入力境界に置いたままになっている。どちらも外部挙動は変えずに直せる境界の問題で、放置すると出力のテストと将来の表示変更が困難になる。

## What Changes

- `core` に `LineSink` ポートを置き、`ui` が端末実装を提供する。yt-dlp の行出力を注入可能にし、テストは記録用 sink を使う
- `infra::process::run_ytdlp` は `LineSink` を受け取り、自分では端末へ書かない
- `ytdlp_argv` を `cli` から `video` へ移し、`cli` は入力解析だけを担う
- `video.rs` から `crate::cli` への依存を消す
- 上記に伴う unit test を追加し、出力行の ANSI / bare CR 不在を自動検証する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。出力内容・入力形式・終了コードは一切変えないため、`.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 変更: `src/ui/mod.rs`、`src/ui/tests.rs`、`src/infra/process.rs`、`src/infra/tests.rs`、`src/video.rs`、`src/cli.rs`、`src/cli/tests.rs`
- 外部挙動: 不変（同じ行が同じストリームへ同じ順序で出る）
- 既存 spec / bootstrap / 6561 オラクルには影響しない
