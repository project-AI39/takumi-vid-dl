# Tasks

前提: `video-download` が archive 済みで、unit 93 / integration 2、spec 5件、active change 0 を基準とする。外部挙動（出力内容・入力形式・終了コード）は不変であること。

## 1. 行出力の境界を揃える

- [x] 1.1 `core::output::LineSink` ポートと `ui::TerminalLines` 実装を追加する。verify: `cargo build` が通り、`core` が端末 API に依存しないこと
- [x] 1.2 `infra::process::emit_lines` / `run_ytdlp` を `LineSink` 受け取りへ変更し、`println!` / `eprintln!` を消す。verify: `infra/process.rs` に `println!` / `eprintln!` が残っていないこと
- [x] 1.3 記録用 sink で `\r` / `\r\n` / 通常行の出力を検証する unit test を追加する。verify: 行の内容・順序・ストリーム区別が従前どおりである test が pass すること
- [x] 1.4 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（94+2 / fmt 0 / warning 0 / process の print 0）

## 2. argv 構築の所有権を移す

- [x] 2.1 `ytdlp_argv` を `cli.rs` から `video.rs` へ移し、`video` から `crate::cli` への依存を消す。verify: `video.rs` に `crate::cli` が無く、`cargo build` が通ること
- [x] 2.2 既存の argv test を新しい場所へ移し、順序・空引数・URL 末尾の結合を検証する。verify: `cargo test` が pass すること
- [x] 2.3 S2 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（video.rs の crate::cli 依存 0 / fmt 0 / warning 0 / 94+2）

## 3. 最終受入

- [x] 3.1 全ゲートを通し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` 93+2（追加分を含む pass）/ 6561 pass / 非TTY の ANSI・bareCR なし / 引数なし起動の比較行一致 / 実 TTY の表示がユーザー確認で従来どおり / `openspec validate --all --strict` pass（5 spec + 1 change） — PASS（94+2 / fmt 0 / warning 0 / 6561 pass / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認 / validate 6件）
