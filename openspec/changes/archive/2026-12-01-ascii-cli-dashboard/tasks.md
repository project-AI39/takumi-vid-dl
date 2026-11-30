# Tasks

## 1. バナーとフッター

- [x] 1.1 80 文字の `=` で囲むバナーにブランド名・バージョン・`mode: cli`・起動時刻を出力する。verify: 出力の先頭3行がバナー形式で、起動時刻が `YYYY-MM-DD HH:MM:SS` であること
- [x] 1.2 処理の最後に 80 文字の `=` フッターを出力する。verify: 出力の最終行が 80 文字の `=` であること

## 2. セクション見出しとタグ付き行

- [x] 2.1 `+--- [ NAME ] ---...` 形式の見出しを 80 幅で出力する。verify: `+--- [ PREFLIGHT ]` / `RUNTIME` / `COMMAND` / `LOG` / `RESULT` がすべて出力されること
- [x] 2.2 `CHK` / `ENV` / `CMD` / `LOG` / `RES` タグと `|` で列を揃える。verify: 各行が `  XXX  |` で始まること
- [x] 2.3 `[ OK ]` / `[ ERROR ]` を右揃えで揃える。verify: preflight 行のマーカーが同じ列で終わること

## 3. Preflight

- [x] 3.1 bootstrap の 8 段階を `CHK` 行で出力する。verify: 8 行の `CHK` が出力されること
- [x] 3.2 各段階に短いラベルと説明文を割り当てる。verify: `os detection` と `version check` のラベルが表示されること

## 4. Runtime

- [x] 4.1 platform / runtime dir / yt-dlp dir / node / ffmpeg / ffprobe / yt-dlp を `ENV` 行で表示する。verify: 7 行の `ENV` が出力されること
- [x] 4.2 yt-dlp dir を runtime paths から取得する。verify: yt-dlp dir の値が空でないこと

## 5. Command と Log

- [x] 5.1 実行コマンドを `CMD` 行で 1 行表示する。verify: コマンド全文が 1 行で出力されること
- [x] 5.2 yt-dlp の raw 行を `LOG  | ` prefix で字下げせずに出力する。verify: yt-dlp の行が `LOG  |` で始まること
- [x] 5.3 長い行も折り返さず 1 行で出力する。verify: 100 文字を超える行がそのまま出力されること

## 6. Result

- [x] 6.1 `RES` 行で status と finished 時刻を表示する。verify: `RES  | status        : OK     finished: YYYY-MM-DD HH:MM:SS` 形式であること
- [x] 6.2 download status を `Download status: OK/WARN/ERROR` で表示する。verify: 最終行が `Download status:` で始まること

## 7. ドキュメント

- [x] 7.1 README の表示例を新しいダッシュボード形式へ更新する。verify: README に新しいセクション構成が記載されていること

## 8. ゲートと実機確認

- [x] 8.1 `cargo fmt --check` exit 0、`cargo build` warning 0、`cargo test` 失敗 0、`openspec validate --all --strict` 全件 pass。verify: 4 コマンドがすべて成功すること
- [x] 8.2 実端末で引数あり起動し、新しいレイアウトが文字化けなく表示されることを確認する。verify: ユーザーが「問題なし」と確認すること
- [x] 8.3 最終ゲート結果を tasks.md へ記録する。verify: 記録が残っていること

## Workflow follow-up

- verify → sync → archive → commit の順で締める。
- push は明示的な指示があるまで行わない。

## Gate results

- cargo fmt --check: exit 0
- cargo build: warning 0
- cargo test: unit 189 pass
- openspec validate --all --strict: 6 items pass
- 実端末確認: 問題なし（ダッシュボード形式）
