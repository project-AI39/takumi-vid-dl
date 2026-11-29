# Tasks

前提: `ratatui-download-sections` が archive 済みで、spec 5件 / 37 requirements、unit 127件を基準とする。描画順・色・幅・状態・終了コードは変更しない。

## 1. spec を更新する

- [x] 1.1 `openspec changes show panel-section-labels --json --deltas-only` 相当の差分で、`cli-progress-display` の9 requirement と `video-download` の1 requirement が MODIFIED され、既存シナリオ名がすべて保持されていることを確認する。verify: `openspec validate panel-section-labels --strict` が valid であること

## 2. 表示名を更新する

- [x] 2.1 `src/ui/render.rs` の `TAGLINE` を `portable video downloader` に変更し、6つの区切り見出しを `Bootstrap` / `Runtime` / `Status` / `yt-dlp Command` / `yt-dlp Output` / `Download Status` に変更する。verify: `render_panel` の出力に旧名（`portable runtime bootstrap` / `Progress` / `Result` / `Summary` / `Command` / `Download` / `Download Result`）が残らない unit テストが pass すること
- [x] 2.2 `src/ui/tests.rs` の期待値を新しい名前に更新する。verify: 描画順、幅144文字、色、10描画行、issue 蓄積、プロンプト保持の既存テストがすべて pass すること

## 3. ドキュメントとゲート

- [x] 3.1 `README.md` のセクション名を新しい名前に更新する。verify: 旧名が残っていないこと
- [x] 3.2 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 127件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 127 / validate 6件）
- [x] 3.3 実端末で新しい見出しが表示されることを確認し、結果を task 行へ追記する。verify: タグラインと6セクションが新しい名前で、描画順・幅・プロンプトが従来どおりであること。ユーザー確認による — PASS（6つの新名とタグラインを実端末で確認、描画順・幅144・プロンプト保持も従来どおり）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
