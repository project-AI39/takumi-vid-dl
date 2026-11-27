# Tasks

## 1. Snapshot と描画の簡素化

- [x] 1.1 `Snapshot` を `stage: Option<(Stage, StageStatus)>`、`progress: Option<Progress>`、`log: Option<String>` に置き換え、`apply_event()` を対応させる。`cargo test ui` で progress イベント受信後に Snapshot が更新されること。
- [x] 1.2 `render()` を先頭2行だけに status と progress bar を描画するように変更し、`Layout` / `Block` / `Borders` / `Style` / `Color` / `Stage::all()` による一覧表示を削除する。`cargo test ui` で status と progress が表示され、枠線と段階一覧が表示されないこと。

## 2. イベント駆動への変更

- [x] 2.1 `ui::run()` から `tokio::time::interval` を削除し、溜まったイベントを `try_recv()` でまとめて適用してから `LineProgress` で描画する。同じ行内容なら再描画せず、変化時だけ書き換える。`cargo test ui` でイベント前に再描画されず、変化後に1回だけ描画されること。
- [x] 2.2 非 TTY 環境では Ratatui を初期化せず、イベントを捨てて最終行だけを返す既存挙動を維持する。`cargo test ui` が成功し、`cargo run --quiet` の出力に ANSI エスケープシーケンスが含まれないこと。
- [x] 2.3 progress を整数パーセントなどの表示単位に丸め、前回描画した2行をキャッシュして同一内容の再描画をスキップする。`cargo test ui` で同じ表示値の複数イベントが1回の描画にまとめられ、同一内容では0回になること。

## 3. 端末モードの非侵入

- [x] 3.1 `TerminalGuard` と `enable_raw_mode()` / `disable_raw_mode()` の利用を削除する。`grep` で raw mode / alternate screen の呼び出しが残っておらず、`cargo test` が成功すること。

## 4. 統合確認

- [x] 4.1 TTY 環境で `cargo run --quiet` を実行し、status と progress が行出力で表示され、完了後に最終結果が行出力されることを確認する。非 TTY では行出力のみであること。
- [x] 4.2 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 で、意図しない変更がないことを確認する。

## 5. Ratatui 完全廃止と行 writer

- [x] 5.1 `Cargo.toml` から `ratatui` と `crossterm` を削除し、`cargo check` が成功すること。
- [x] 5.2 `src/ui.rs` から `Frame` / `Terminal` / `Gauge` / `Paragraph` / `TestBackend` を削除し、`std::io::Write` ベースの `LineProgress` を追加する。`grep` で ratatui / crossterm 参照が残っていないこと。
- [x] 5.3 `status_line()` / `progress_line()` を純粋関数にし、`[#####-----] 50%` 形式と整数パーセントの丸めを unit test で確認する。
- [x] 5.4 `LineProgress` の `write_line()` / `clear()` を `Vec<u8>` に対してテストし、`\r`、padding、clear、改行終端、ANSI 不在を確認する。
- [x] 5.5 実起動でシェルプロンプトが最終行と連結せず、progress 行が残らないことを確認する。非 TTY では `\r` が出力されないこと。
- [x] 5.6 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 6. 完了 Progress と残イベントの解消

- [x] 6.1 `http::download_stream()` のループ後に `received == total` の完了 Progress を1回送信する。`cargo test http` で完了イベントが1回だけ発火すること。
- [x] 6.2 `ui::run()` のタスク完了時に `rx.try_recv()` で残イベントを全部適用してから最終処理へ進む。`cargo test ui` で未処理 Progress が欠けないこと。
- [x] 6.3 `LineProgress` に最終行の上書き表示を追加し、progress 行より短い最終行でも行末に空白が残らないようにする。`src/main.rs` の二重出力を削除する。`cargo test ui` で改行終端と空白除去を確認する。
- [x] 6.4 再ダウンロードから実行し、progress が 100% まで表示され、最終行・シェルプロンプトが連結せず余分な空白も残らないことを確認する。
- [x] 6.5 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## Workflow follow-up

- レビュー後に `openspec verify` で実装を確認し、承認されてから change を archive する。
- push は明示的な依頼があるまで行わない。
