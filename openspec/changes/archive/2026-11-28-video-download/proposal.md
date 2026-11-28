# Proposal

前提: `bootstrap-contract-gaps` が archive 済みで、bootstrap は既存 spec どおりに動作する。同 change の design で入力形式 `URL -- <yt-dlp argv...>` と、bootstrap 完了後の plain line 出力が決定済みである。

## Why

現状の CLI は引数なしの bootstrap だけが動作し、`Args` は URL と yt-dlp 引数を保持できるが `parse()` がすべての引数を拒否する。ダウンロード phase も `Prepare` 1段階で `Skipped` を返す骨格のままである。bootstrap が契約どおりになった今、製品の目的である「URL から動画をダウンロードする」機能を、決定済みの契約に沿って実装する必要がある。

## What Changes

- `Args::parse_from` で `<URL> [-- <yt-dlp argv...>]` を解釈する。URL は最初の引数、区切り後の引数は yt-dlp へそのまま渡し、シェル文字列は使わない
- 配置済み yt-dlp を直接起動し、ffmpeg / ffprobe を子プロセスから利用できるようにする。ユーザー引数は改変しない
- yt-dlp の stdout / stderr を bootstrap 完了後に通常の行として出力する。TTY でも非 TTY でも ANSI と bare CR を含めず、シェルプロンプトを保持する
- `video` の `PhaseRunner` を準備段階と実行段階に拡張し、既存の fail-fast / 未実行段階 halt を再利用する
- ダウンロードの入力・起動・出力・失敗時報告を新 capability `video-download` の requirement として定義する
- README を復活させ、引数なし起動とダウンロード起動の使い方を記載する

## Capabilities

### New Capabilities

- `video-download`: URL と yt-dlp 引数を受け取り、配置済みツールでダウンロードを実行して結果を行出力する能力

### Modified Capabilities

（なし。引数なし起動の挙動と既存 spec は変更しない）

## Impact

- 変更: `src/cli.rs`、`src/cli/tests.rs`、`src/app.rs`、`src/video.rs`、`src/infra/process.rs`、`src/infra/tests.rs`
- 追加: `openspec/specs/video-download/spec.md`（archive 時）、`README.md`
- 既存の bootstrap / UI パネル / 6561 パターン検証は変更しない
- ダウンロードは配置済み yt-dlp が利用可能であることを前提とし、ネットワークを使う実動作確認はユーザーが行う
