# Design

## Context

動機は `proposal.md - Why` を参照。現状 `infra/process.rs` の `emit_lines` が `println!` / `eprintln!` を直接呼び、`video.rs` が `crate::cli` の `ytdlp_argv` を参照している。依存方向を揃えれば、infra は process / fs / HTTP だけを持ち、端末出力と argv 構築はそれぞれ別の層へ移せる。外部から見える出力・入力形式・終了コードは変えない。

## Goals / Non-Goals

**Goals:**

- 端末出力の責務を `infra` から `ui` へ移す
- 行出力を注入可能にし、ANSI / bare CR 不在を unit test で検証する
- argv 構築を `video` へ移し、`video → cli` の依存を消す

**Non-Goals:**

- 出力内容・ストリーム・順序・改行規則の変更
- CLI 入力形式の変更
- フェーズ ライフサイクルや `ProgressState` の変更
- エラー二重出力（別件として spec 判断が必要なため対象外）

## Decisions

### 1. `LineSink` は `core` のポートとして定義し、`ui` が実装する

`core::output::LineSink` を `fn line(&self, text: &str, stderr: bool)` だけを持つ trait として追加する。本番実装 `ui::TerminalLines` は `println!` / `eprintln!` を呼ぶ。テストは行を記録する sink を使う。

```
core::output::LineSink  <---- infra::process (利用)
        ^
        |
   ui::TerminalLines    <---- app (注入)
```

- 代替案 A: trait を `ui` に置く → 却下。`infra → ui` の逆依存が生まれるため。
- 代替案 B: `Fn(&str)` クロージャを渡す → 却下。stdout / stderr の区別とテスト用記録が読みにくくなるため。

### 2. `run_ytdlp` は sink を受け取り、`tokio::join!` で2ストリームを読む

`emit_lines` は `&dyn LineSink` へ行を渡すだけになり、`infra` は端末定数を持たない。読み取りは `tokio::join!` で stdout / stderr を同時にポールし、その後に `child.wait()` する。

- 代替案 A: `tokio::spawn` を使う → 却下。`'static` を満たすために `Arc<dyn LineSink + Send + Sync>` が必要になり、仕組みが重くなるため。
- 代替案 B: 現在の `println!` を残す → 却下。この change の目的そのものなので採用しない。

### 3. `ytdlp_argv` を `video` へ移す

URL とユーザー引数から yt-dlp の argv を組み立てる関数は、入力境界ではなくダウンロードのドメイン知識なので `video.rs` に置く。`cli.rs` は `Args` の解釈だけを担う。

- 代替案 A: `core` へ置く → 却下。6プラットフォームのツール配置と結びつく知識で、汎用ドメインではないため。
- 代替案 B: 現状維持 → 却下。`video → cli` の依存が残り、層の方向が素直にならないため。

### 4. 挙動不変の確認

同じ文字列が同じ順で同じストリームへ出ること、`\r` / `\n` の正規化が変わらないことを test で固定する。これにより `skip_specs: true` を維持できる。

## Risks / Trade-offs

- [`join!` の完了待ちで子プロセスが止まる] → 出力パイプはプロセス終了時に閉じるため、読み取りは完了する。子プロセスがパイプを開いたまま残すケースは想定外
- [`Box<dyn LineSink>` による動的呼び出し] → 行ごとの1仮想呼び出しで、ダウンロード処理のボトルネックにはならない
- [既存 test の参照切れ] → `cli::ytdlp_argv` を参照する test を `video::ytdlp_argv` へ更新し、統一後に `cargo test` を通す

## Migration Plan

1. S1: `core::output::LineSink` と `ui::TerminalLines` を追加し、process の注入へ切り替える
2. S2: `ytdlp_argv` を video へ移し、依存を消す
3. S3: 最終ゲート（fmt / build / test / 6561 / 出力比較 / 実 TTY）

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。エラー二重出力は外部挙動を伴うため本 change の対象外とし、必要になったら別 change で spec 判断を行う。
