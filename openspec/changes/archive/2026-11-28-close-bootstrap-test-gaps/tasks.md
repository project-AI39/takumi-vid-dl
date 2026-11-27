# Tasks

## 1. 一時成果物の cleanup 検証

- [x] 1.1 `ScriptedRunner` に `Fn(&mut BootstrapContext)` の setup クロージャを追加し、一時 ZIP / yt-dlp / 展開ディレクトリを注入できるようにする。`cargo test bootstrap` で既存の24ケースと6561ケースが壊れずに通ることを確認すること。
- [x] 1.2 `orchestrate_with` 経由で、成功・失敗の両方について3種類すべての成果物が消えることを検証するテストを追加する。`cargo test bootstrap` で両ケースが通り、`TestRoot` 配下に残りがないことを確認すること。
- [x] 1.3 既存の `cleanup_removes_temporary_artifacts` を3種類すべてへ拡張する。`cargo test bootstrap` で3種類すべてが削除されることを確認すること。

## 2. オラクルの独立検証

- [x] 2.1 可読ケース表の重複 Done 行を、複数スキップ・失敗後スキップ・全スキップの混合ケースへ置き換える。`cargo test bootstrap` で混合ケースの手書き期待値と `expected_from_script` が一致することを確認すること。
- [x] 2.2 `expected_from_codes` に、最初の `fail` より前の `halt` と、`fail` 以降の `halt` 以外を検出する検証を追加する。`cargo test bootstrap` で不正な期待値表なら panic することを確認すること。

## 3. UI ループのテスト可能性

- [x] 3.1 `ui.rs` のパネル側ループを `PanelWriter<W: Write>` を引数で受け取る関数へ切り出し、`run()` を TTY 判定と writer 選択だけの薄いラッパーにする。`cargo build` が成功し、既存の描画テストがすべて通ることを確認すること。
- [x] 3.2 切り出したループへ完了状態を送り、最終パネルを描画して終了することを検証するテストを追加する。`cargo test ui` で成功・失敗の両完了状態が通ることを確認すること。
- [x] 3.3 非 TTY 側しか通っていない `ui_run_closes_when_channel_closes` を実態に合う名前へ改名する。`cargo test ui` で改名後も通ることを確認すること。

## 4. watch の公開順序

- [x] 4.1 `run_script` に状态的コレクタを追加し、各段階で `Running` → 確定の順に1回だけ公開されることを検証するテストを追加する。`cargo test bootstrap` で公開列が期待どおりであることを確認すること。

## 5. Result 行と helper の強化

- [x] 5.1 setup クロージャで `ctx.versions` を注入し、失敗時 Result にバージョン行が残ることを検証する。`cargo test bootstrap` でバージョン行が検出されることを確認すること。
- [x] 5.2 `orchestrate_with` の戻り値と公開された `Result.lines` が成功時に一致することを検証する。`cargo test bootstrap` で一致することを確認すること。
- [x] 5.3 `assert_state` で段階 ID と順序を `Stage::ALL` と比較する検証を追加する。`cargo test bootstrap` で6561ケースが壊れずに通ることを確認すること。

## 6. 全体検証

- [x] 6.1 `cargo fmt --check` / `cargo build` / `cargo test` を実行し、既存テストを含めてすべて成功することを確認すること。
- [x] 6.2 実 TTY で起動表示が従来どおりであること、テスト後に一時ディレクトリが残らないこと、6561ケースの実行時間が数秒以内であることを確認すること。テスト setup / teardown のみでファイル操作が発生し、ループ内では I/O がないことをコードレビューで確認すること。

## Workflow follow-up

- レビュー後に sync / archive / commit を依頼された場合のみ実施する。
