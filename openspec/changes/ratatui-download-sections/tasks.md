# Tasks

前提: `download-output-display` が archive 済みで、spec 5件 / 37 requirements、unit 114件を基準とする。bootstrap の8段階・Summary・端末モード禁止・認証情報マスク・終了コード契約は変更しない。

## 1. ダウンロード表示状態を追加する

- [x] 1.1 `src/core/events.rs` に `DownloadStarted` / `DownloadLine` / `DownloadIssue` / `DownloadFinished` を追加し、`src/core/progress.rs` の `ProgressState` に `DownloadDisplay`（Command 行、10行のログ、最大10行の警告/エラー、stderr 行数、Result）を追加する。verify: `src/core/tests.rs` でイベント適用後の状態、ログと issue が10行で頭打ちになることの unit テストが pass すること
- [x] 1.2 bootstrap のみのケースでは download イベントが発行されないことを確認する。verify: 既存 6561 パターンの EventShape が変わらないこと

## 2. ratatui 描画を統合する

- [x] 2.1 `src/ui/render.rs` の `render_panel` に、bootstrap の Summary の後ろへ Command / Download / Download Result を追加する。パネル幅を144文字（本文幅140）に広げる。Download は行の増加に応じて最大10描画行まで伸び、空行はパディングしない。長いログ行は切り詰めずに折り返す。Download Result には警告/エラー行を古い順に最大10描画行まで色付きで並べ、最後に状態マーク付きの最終ラベルを置く。verify: `src/ui/tests.rs` で3セクションの順序、10描画行固定、幅144、issue の色分けと最大10行、bootstrap の8段階と Summary が不変であることの unit テストが pass すること
- [x] 2.2 `PanelWriter` の高さ変化が Command 追加時と issue 追加時、最終ラベル時だけ増えることを確認する。verify: 通常ログ更新で高さが10行まで増え、以降は変わらず、issue が10行で打ち切られ、最後の描画でプロンプトが上書きされない unit テストが pass すること

## 3. 行出力を状態へ切り替える

- [x] 3.1 TTY 用 `LineSink` を、ANSI と bare CR を落として本文幅で折り返した描画行ごとに `DownloadLine` イベントを発行する実装に変更する。stderr の行数は元の行で数える。非 TTY 用は従来どおり全行を直接出力する。verify: 両モードの unit テストで、TTY は折り返し後の末尾10描画行、非 TTY は全行が残り、ANSI / bare CR が無いこと
- [x] 3.2 `src/app.rs` の `drop(tx)` を download の Result 表示後まで遅らせ、`DownloadStarted` / `DownloadLine` / `DownloadIssue` / `DownloadFinished` を発行する。verify: scripted runner のテストで Command → Download → Download Result の順に状態が公開され、引数なしでは download イベントが出ないこと

## 4. ドキュメントとゲート

- [x] 4.1 `README.md` に、TTY では末尾10行パネル、非 TTY では全行出力であることを記載する。verify: 「書き足しのみ」や「末尾10行で丸める」と読める古い記述が残っていないこと
- [x] 4.2 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 120件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 127 / validate 6件）
- [x] 4.3 S2 ゲートを実行し、結果を task 行へ追記する。verify: 非 TTY で ANSI と bare CR なし・全行出力、TTY で幅144文字・折り返し・最大10描画行まで成長・再描画・プロンプト保持、引数なし起動の比較行が一致すること — PASS（非TTY ESC 0 / bareCR なし / 全行出力 / 比較行一致 / PRIVATE マスク保持 / 実TTY ユーザー確認で幅・折り返し・成長・プロンプト良好）
- [x] 4.4 実ダウンロードで表示を確認し、結果を task 行へ追記する。verify: Command が折り返し全文で出ること、認証情報が PRIVATE になること、Download が10行で更新されること、警告/エラーが Download Result に色付きで蓄積され最後にラベルが出ること、シェルプロンプトが保持されること。ユーザー確認による — PASS（幅144・折り返し・最大10描画行・Error 赤/Warning 黄・「● 正常 / ● 問題あり / ✗ エラー」マーク・プロンプト保持を実端末で確認）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
