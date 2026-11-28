# Tasks

前提: `output-encoding-default` が archive 済みで、spec 5件 / 35 requirements、unit 106件を基準とする。bootstrap の8段階・パネル意匠・yt-dlp への argv 契約は変更しない。

## 1. Command セクションを実装する

- [x] 1.1 `src/video.rs` に、yt-dlp の実行ファイルと確定済み argv から表示用コマンドを作る関数を追加する。既定値（JS / ffmpeg / encoding）を含む全文を折り返して表示し、切り詰めない。verify: unit テストで全文が含まれ、折り返し後も情報が失われないこと
- [x] 1.2 表示用 argv のクローンに対して `-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` と、それらの `=` 付き・短縮連結形（`-uVALUE` / `-u=VALUE` / `-pVALUE` / `-p=VALUE`）の値だけを `PRIVATE` に置き換える。最初の `--` 以降は走査しない。verify: 各形式（短期 `=` 付きを含む）の値が消え、フラグ名が残り、実行用 argv は変更されないことのテストが pass すること

## 2. Download / Result セクションを実装する

- [x] 2.1 `src/ui.rs` の行出力を書き足し方式に変更する。yt-dlp の行を解析せず、届き次第そのまま下端へ追加し、全ログをメモリに保持しない。ANSI エスケープと bare CR を除去し、最後を改行で終わらせる。verify: 行が順に追加され、再描画しないこと、ANSI / bare CR が残らないことの unit テストが pass すること
- [x] 2.2 stderr の行数を数え、Result を `正常` / `問題あり（stderr N行）` / `エラー（exit code N）` のいずれかで表示する。WARNING のみで exit 0 なら終了コード 0 を維持する。verify: 3状態それぞれの unit テストが pass すること

## 3. 結線とドキュメント

- [x] 3.1 `src/app.rs` を、bootstrap パネル確定後に Command / Download / Result の順で出力するよう変更する。非 TTY ではパネルを出さず、同じ順で通常行を出す。verify: scripted runner のテストで順序が保証され、引数なしではダウンロード表示が出ないこと
- [x] 3.2 `README.md` に Command / Download / Result の説明、マスク対象と限界、`WARNING` では終了コードが変わらないことを記載する。verify: 旧 `<URL> -- <argv>` や「素の行だけ」と読める記述が残っていないこと

## 4. ゲート

- [x] 4.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 112件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 114 / validate 6件）
- [x] 4.2 S2 ゲートを実行し、結果を task 行へ追記する。verify: 非 TTY で ANSI と bare CR なし、引数なし起動の比較行が一致、実 TTY の bootstrap パネル・プロンプト・最終改行が従来どおりであること — PASS（非TTY ESC 0 / bareCR なし / platform・runtime・4バージョン行一致 / 引数なしでは Command なし / `--version` で3セクション表示 / 実TTY ユーザー確認でプロンプト・改行が従来どおり）
- [x] 4.3 実ダウンロードで Command 全文・マスク・書き足し・Result が正しく表示されることを確認し、結果を task 行へ追記する。verify: 既定値込みのコマンドが全文出ること、テスト用の `--password` 値が `PRIVATE` になること、yt-dlp 行が順に追加されること、Result が `正常` または `問題あり` になること。ユーザー確認による — PASS（生バイト確認で `--js-runtimes` / `--ffmpeg-location` / `--encoding utf-8` と `PRIVATE` を含み `TESTSECRET` を含まない、ESC 0件、yt-dlp が exit 2 のとき Result が `エラー（exit code 2）`、実TTY ユーザー確認で表示・プロンプト良好）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
