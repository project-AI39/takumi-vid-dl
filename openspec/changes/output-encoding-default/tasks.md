# Tasks

前提: `ytdlp-argv-passthrough` が archive 済みで、spec 5件 / 34 requirements、unit 101件を基準とする。実ダウンロードは成功済みで、残る問題は日本語ファイル名の表示のみ。

## 1. CLI 入力境界に --encoding の走査を追加する

- [x] 1.1 `src/cli.rs` の走査に `--encoding` と `--encoding=...` を追加し、検出した場合は UTF-8 既定値を入れない判定値 `wants_encoding_default` を保持する。verify: `src/cli/tests.rs` で「指定なし→true」「`--encoding cp932`→false」「`--encoding=cp932`→false」「最初の `--` 以降は走査しない」の4ケースが pass すること

## 2. yt-dlp の argv に UTF-8 既定値を追加する

- [x] 2.1 `src/video.rs` の `DownloadRequest` / `ytdlp_argv` に `wants_encoding_default` を追加し、指定が無い場合だけ `--encoding utf-8` をユーザー argv の前方へ追加する。verify: `src/video/tests.rs` で「指定なし→追加」「ユーザー指定あり→追加しない」「同値形式→追加しない」「`--` 区切り→走査停止」の4ケースが pass すること
- [x] 2.2 `src/app.rs` の `download_request` が新しい判定値を移送するように更新する。verify: `src/app/tests.rs` で `--encoding cp932` を渡したときに `wants_encoding_default` が false になること、引数なしでは download 要求が生成されないこと、unit 101件以上が pass すること

## 3. ドキュメントを更新する

- [x] 3.1 `README.md` に、yt-dlp の出力が UTF-8 に固定されること、`--encoding` で上書きできること、上書きすると文字化けが戻る可能性があることを記載する。verify: 旧方式（`chcp` / `PYTHONIOENCODING` / PowerShell `OutputEncoding`）を推奨する記述が残っていないこと

## 4. ゲート

- [x] 4.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 105件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 106 / validate 6件）
- [x] 4.2 S2 ゲートを実行し、結果を task 行へ追記する。verify: 非 TTY で ANSI と bare CR なし、引数なし起動の比較行が一致、実 TTY のパネル・プロンプトが従来どおりであること — PASS（非TTY ANSI・bareCR なし / platform・runtime・4バージョン行一致 / 実 TTY 提示でパネル・プロンプト・最終改行が従来どおり）
- [x] 4.3 実ダウンロードで日本語ファイル名が正しく表示されることを確認し、結果を task 行へ追記する。verify: cp932 環境でダウンロードした際に `【` が文字化けせず、ディスク上のファイル名と一致すること。ユーザー確認による — PASS（生バイトを UTF-8 デコードして `【` 保持一致・U+FFFD 0件・ESC 0件、実 TTY でも `【Blue Archive⧸MMD】...` が正しく表示）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
