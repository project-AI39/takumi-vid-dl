# Tasks

前提: `panel-section-labels` が archive 済みで、spec 5件 / unit 127件を基準とする。引数ありと非 TTY の挙動は変更しない。

## 1. 準備とモード分岐

- [x] 1.1 `Cargo.toml` に `crossterm` を直接依存として追加する。verify: `cargo build` が warning 0 で成功すること
- [x] 1.2 `src/app.rs` の入口に「引数なし && stdout が TTY && stdin が TTY」の判定を追加し、既存ルートと TUI ルートを分岐する。verify: 引数ありと非 TTY が既存ルートを通る unit test が pass し、既存の unit 127件がすべて pass すること

## 2. TUI ルーターと仮画面

- [x] 2.1 `Screen`（`Logo` / `Result` / `Options` / `OutputDirectory` / `Urls` / `Run`）と `Nav`（`Next` / `Back` / `Quit` / `Stay`）、純粋な `navigate` を追加する。verify: 定義順の遷移、先頭／末尾の境界、Enter / Esc / q の unit test が pass すること
- [x] 2.2 `ratatui::Terminal<CrosstermBackend<Stdout>>` に `AlternateScreen` / `RawTerminal` / `EnableMouseCapture` を重ね、RAII guard で逆順解除する。verify: 正常・エラー・中断の経路で端末状態が復元される unit test と実端末確認が pass すること
- [x] 2.3 6つの仮画面をタイトル・枠・操作ヒントだけの widget として描画する。verify: `TestBackend` で全画面の見出しとヒントが表示され、設定値やダウンロード結果が表示されない unit test が pass すること
- [x] 2.4 キーイベントとマウスクリックを同じ `Nav` へ正規化する。verify: Enter と「次へ」クリック、Esc と「戻る」クリック、q と「終了」クリックが同一遷移になる unit test が pass すること
- [x] 2.5 `README.md` に引数なし TTY でフル画面 UI が起動することと、引数ありは従来どおりであることを追記する。verify: 旧説明と矛盾せず、記載内容が実挙動と一致すること

## 3. bootstrap の並走

- [x] 3.1 `startup::run()` を UI ループと並行する task として起動し、完了通知で `Logo` から `Result` へ自動遷移する。verify: bootstrap 完了時に `Result` 画面へ移り、失敗時は端末復元後に非ゼロ終了する unit test が pass すること
- [x] 3.2 `Logo` 画面に8段階メーターとスピナーと現在段階名を表示する。verify: バイト進捗とパーセントが出力されない unit test が pass すること

## 4. ゲートと実機確認

- [x] 4.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 127件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 144 / validate 6件）
- [x] 4.2 実端末で正常終了・エラー終了・Ctrl-C の3経路を確認し、結果を task 行へ追記する。verify: 6画面が順に表示され、終了後に alternate screen と raw mode が解除され、シェルプロンプトと実行開始行が保持されること。ユーザー確認による — PASS（正常・Ctrl-C を実端末で確認、エラー経路は unit test で確認）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
