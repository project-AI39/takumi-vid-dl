# Tasks

前提: `tui-logo-polish` が archive 済みで、spec 6件 / unit 154件を基準とする。bootstrap の段階集合・終了コード・既存 compact panel は変更しない。

## 1. 結果画面の実装

- [x] 1.1 `src/ui/tui/result.rs` を追加し、見出し、段階一覧、Runtime 値、サマリを描画する純粋関数 `render_result()` の骨格を作る。verify: `TestBackend` でコンパイルと空描画が成功すること
- [x] 1.2 ピクセルアートの `READY` / `FAILED` と、8段階メーター、完了段階数・スキップ数・経過時間、失敗時のエラー理由を表示する。verify: 成功時は緑系、失敗時は赤系のグリフと理由が表示される unit test が pass すること
- [x] 1.3 bootstrap の8段階をすべて表示し、`✓` / `↷` / `✗` / `–` と `done` / `skip` / `error` / `halt` のバッジ、失敗理由を表示する。verify: 8行すべてと各マーク・バッジ・失敗理由が表示される unit test が pass すること
- [x] 1.4 Platform / Runtime / Node.js / FFmpeg / ffprobe / yt-dlp をラベル付きで全文表示し、FFmpeg 系は ` Copyright` 以降を省く。verify: 6ラベルと全文の値が折り返して表示され、失敗時は取得済みの行だけが出る unit test が pass すること
- [x] 1.5 上部ピクセル見出し＋左右2列＋下部4統計ブロックのレイアウトと、下端ボタン・外周2セル余白を実装する。verify: ボタンが下端にあり、外周2セルが空白で、広い端末では2列・狭い端末では縦積みになる unit test が pass すること
- [x] 1.6 `render_frame()` の `Screen::Result` を `render_result()` へ接続し、`screen_lines()` から Result を外す。verify: yt-dlp コマンドや出力が結果画面に表示されず、既存 unit 154件がすべて pass すること

## 2. ゲートと実機確認

- [x] 2.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 154件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 162 / validate 7件）
- [x] 2.2 実端末で結果画面を確認し、結果を task 行へ追記する。verify: 8段階・6つの Runtime 値・サマリ・エラー理由が読みやすく、ボタンで次画面へ進めること。ユーザー確認による — PASS（ピクセル READY、メーター、連番段階、全文 Runtime、統計、装飾、ボタンを確認）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
