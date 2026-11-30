# Tasks

## 1. 描画ルートの統一

- [x] 1.1 `ui::run` から `stdout().is_terminal()` による分岐を外し、TTY の有無にかかわらず追記行ループへ進める。verify: 追記行ループが TTY と非 TTY の両方で呼ばれることを検証する unit test が pass すること
- [x] 1.2 `run_panel` / `PanelWriter` / `render_panel` / `render.rs` を残置し、未参照による警告を `#[allow(dead_code)]` で抑える。verify: `cargo build` の warning が 0 で、既存の panel 関連 unit test がすべて pass すること
- [x] 1.3 `app.rs` の `DownloadOutput` 選択を常に `PlainLineSink(stdout(), stderr())` にする。verify: TTY でも yt-dlp の行が状態へ送られず直接出力される unit test が pass すること

## 2. ASCII 出力の実装

- [x] 2.1 段階の完了行を `[ OK ]  <段階名>`、失敗行を `[ ERROR ]  <段階名>: <理由>` に変更する。verify: 追記行の内容を検証する unit test が pass すること
- [x] 2.2 `result_label` を `OK` / `WARN (stderr N lines)` / `ERROR (exit code N)` / `ERROR (no exit code)` の ASCII ラベルへ変更し、既存テストの期待値を更新する。verify: 4パターンの unit test が pass すること
- [x] 2.3 バナーと最終行を ASCII にし、アプリ側出力から ANSI エスケープ・罫線・特殊グリフ・スピナーを排除する。verify: アプリ側の行が ASCII のみで構成される unit test が pass すること
- [x] 2.4 yt-dlp の行は UTF-8 のまま出力し、ANSI エスケープと bare CR だけを除去する。verify: 日本語行が保持され、制御文字だけが落とされる unit test が pass すること
- [x] 2.5 パネル時代の10行切り捨てと折り返しを止め、到着順に全行を1行ずつ追記する。verify: 10行を超えるログが欠けずに出力される unit test が pass すること
- [x] 2.6 ASCII だけでバナー枠、セクション見出し、ドットリーダーによる整列、`#` / `.` の進捗メーターを追加する（実機確認後の追加決定）。verify: 出力が ASCII のみで、枠・見出し・整列・メーターが検証できる unit test が pass すること

## 3. ドキュメント

- [x] 3.1 `README.md` の「ダウンロード時の表示」を ASCII 追記行の説明へ更新する。verify: Ratatui パネル、色、罫線、10行制限に関する記述が残っていないこと

## 4. ゲートと実機確認

- [x] 4.1 `cargo fmt --check` が exit 0、`cargo build` が warning 0、`cargo test` が失敗 0、`openspec validate --all --strict` が全件 pass すること。verify: 4つのコマンドがすべて成功すること
- [x] 4.2 実端末で引数あり起動し、ASCII 追記行が文字化けせず、yt-dlp の日本語出力が保持され、シェルプロンプトが保持されることを確認する。verify: ユーザーが「問題なし」と確認すること
- [x] 4.3 最終ゲート結果（unit 件数、validate 件数、実機確認）を tasks.md へ記録する。verify: 記録が残っていること
- [x] 4.4 新しい ASCII レイアウトを実端末で確認する。verify: ユーザーが「問題なし」と確認すること

## Workflow follow-up

- verify → sync → archive → commit の順で締める。
- push は明示的な指示があるまで行わない。

## Gate results

- cargo fmt --check: exit 0
- cargo build: warning 0
- cargo test: unit 189 pass
- openspec validate --all --strict: 7 items pass
- 実端末確認: 問題なし（80幅の ASCII 枠・見出し・整列・メーター）
