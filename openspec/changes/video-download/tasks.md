# Tasks

前提: `bootstrap-contract-gaps` と `spec-inventory-trim` が archive 済みで、unit 85 / integration 2、spec 4件を基準とする。各ゲートで引数なし起動の platform / runtime directory 行が基準と一致することを確認する（バージョン行は比較対象外）。

## 1. 入力契約

- [x] 1.1 `Args::parse_from` で最初の引数を URL、`--` 以降を yt-dlp 引数として保持する。verify: URL のみ／URL と引数／URL 欠落の3ケースを unit test で確認し、`cargo test` が pass すること
- [x] 1.2 yt-dlp へ渡す引数配列を組み立てる純粋関数を追加し、ユーザー引数が順序・内容ともに改変されないことを確認する。verify: `--` の有無と空引数を含む unit test が pass すること
- [x] 1.3 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（89+2 / fmt 0 / warning 0）

## 2. プロセスと出力

- [x] 2.1 `infra/process.rs` に配置済み yt-dlp の起動と、ffmpeg / ffprobe ディレクトリを先頭にした PATH 構築を追加する。verify: PATH 構築がOSの区切り文字を使う純粋 test が pass し、`Command::args` に配列を直接渡すコードであることを確認すること
- [x] 2.2 stdout / stderr のチャンクを `\n` と `\r` で行分割し、bare CR を残さず改行終端で出力する純粋関数を追加する。verify: `\r` のみ・`\r\n`・途中で切れた行を含む unit test が pass すること
- [x] 2.3 S2 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が pass すること — PASS（91+2 / fmt 0 / warning 0）

## 3. download phase とアプリ境界

- [x] 3.1 `DownloadStep` を `Prepare` / `Execute` の2段階へ拡張し、`PhaseRunner` の fail-fast と未実行段階 halt を維持する。verify: 注入された成功・失敗シナリオで段階呼び出しと公開順を検証する unit test が pass すること
- [x] 3.2 `app::run()` が bootstrap 完了直後に UI task を join し、download phase を no-op sink で実行する。verify: 引数なし起動の 6561 オラクルと出力比較が不変で、`app.rs` に UI join より前の download 実行が無いこと
- [x] 3.3 S3 ゲートを実行し、結果を task 行へ追記する。verify: `cargo test` が追加分を含めて pass / 6561 pass / 実 TTY で引数なし起動の表示がユーザー確認で従来どおり — PASS（93+2 / 6561 pass / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認済み）

## 4. capability spec と README

- [x] 4.1 新 capability spec の delta が strict validate を通り、ADDED requirement 4件すべてに WHEN / THEN シナリオがあることを確認する。verify: `openspec validate video-download --strict` が pass すること — PASS（valid / 4 requirements / 11 scenarios / WHEN 11 / THEN 11）
- [x] 4.2 `README.md` を追加し、引数なし起動と `<URL> -- <yt-dlp argv...>` の使い方、配置先、終了コードを記載する。verify: README のコマンド例が実装と一致することを確認すること — PASS（`Args::parse_from` の区切りと README の例が一致）
- [x] 4.3 最終ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` / 非TTY の ANSI・bareCR なし / 引数なし起動の比較行一致 / `openspec validate --all --strict` pass（4 spec + 1 change） — PASS（93+2 / fmt 0 / warning 0 / ANSI・bareCR なし / 比較行一致 / validate 5件 / S3 で TTY 確認済み）
