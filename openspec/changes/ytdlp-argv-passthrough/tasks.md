# Tasks

前提: 全 change が archive 済みで、spec 5件 / 32 requirements、unit 94件を基準とする。`docs/yt-dlp_README.md` は参考資料として配置済み（tracked 判断は今回の対象外）。

## 1. CLI 入力境界を OsString 化する

- [x] 1.1 `src/cli.rs` の `Args` を `argv: Vec<OsString>` と `wants_js_default: bool` へ変更し、`parse_from` が OS から受け取った値を解釈せず保持する。verify: `src/cli/tests.rs` に空 argv、`--` を含む argv、不正 UTF-8 を模した `OsString` の保持テストが pass すること
- [x] 1.2 JS ランタイムと ffmpeg / ffprobe の指定走査を実装する。verify: `--js-runtimes` / `--js-runtimes=...` / `--no-js-runtimes` と `--ffmpeg-location` / `--ffmpeg-location=...` の検出、および最初の `--` 以降を走査しないテストが pass すること（ffprobe 個別フラグは存在しないため走査しない）

## 2. yt-dlp の argv 構築と起動を更新する

- [x] 2.1 `src/video.rs` の `DownloadRequest` / `Prepared` / `ytdlp_argv` を `OsString` ベースへ変更し、JS と ffmpeg / ffprobe の既定値をユーザー argv の前方へ追加する。verify: `src/video/tests.rs` で JS・ffmpeg それぞれの「指定なし→既定値追加」「ユーザー指定あり→追加しない」「同値形式→追加しない」「`--` 区切り→走査停止」のケースが pass すること
- [x] 2.2 `src/infra/process.rs` の `run_ytdlp` を `&[OsString]` 受け取りへ変更する。verify: `cargo build` が warning 0 で通り、process の既存テストが pass すること

## 3. アプリ順序とドキュメントを更新する

- [x] 3.1 `src/app.rs` を `argv.is_empty()` 判定と新しい `DownloadRequest` へ合わせる。verify: 引数なしでは yt-dlp が起動せず、引数ありでは bootstrap 完了後に起動することを scripted runner のテストで確認すること
- [x] 3.2 `README.md` のダウンロード例を yt-dlp 形式へ更新し、単一値オプションと追加型オプションの違い、`--no-js-runtimes` と `--ffmpeg-location` による上書き方法、ffmpeg / ffprobe が1ディレクトリでセット指定されることを記載する。verify: 記載例が delta spec のシナリオと一致し、旧 `<URL> -- <argv>` 例が残っていないこと

## 4. ゲート

- [x] 4.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 94件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 101 / validate 6件）
- [x] 4.2 S2 ゲートを実行し、結果を task 行へ追記する。verify: 非 TTY で ANSI と bare CR なし、引数なし起動の比較行が一致、実 TTY の開始行・パネル・プロンプト・最終表示が従来どおりであること — PASS（非TTY ANSI・bareCR なし / platform・runtime・4バージョン行一致 / `cargo run -- --version` と直接 exe の `--version` で yt-dlp 行がパネル後に出力 / TTY ユーザー提示で開始行・パネル・プロンプト・最終改行が従来どおり）

## Workflow follow-up

- 実ダウンロードの受入確認はユーザーが行う。その際 `--color always` で ANSI が出るかを確認し、必要なら出力側の堅実化（案2）を別 change として起案する
- 全タスク完了後に verify → archive → commit を行う
