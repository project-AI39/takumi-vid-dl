# Tasks

## 1. Ratatui Buffer による progress 描画

- [x] 1.1 `Cargo.toml` に `ratatui` を追加し、`cargo check` が成功すること。
- [x] 1.2 `render_progress_buffer()` を追加し、`Gauge` を1行の `Buffer` に描画して文字列を返す。`cargo test ui` で1行の progress text と整数パーセントを確認すること。

## 2. 行出力との併用

- [x] 2.1 `LineProgress` の progress 出力を `render_progress_buffer()` の結果に置き換え、`Terminal` / backend / crossterm 参照を削除する。`grep` で backend / raw mode / alternate screen が残っていないこと。
- [x] 2.2 既存のイベント drain と表示値差分チェックを維持する。`cargo test ui` で同じ表示値では再描画されず、変化時だけ1回描画されること。

## 3. 完了時と非 TTY

- [x] 3.1 `finish()` が progress 行を消去し、空行を挟まずに最終行を改行付きで出力する。`cargo test ui` で progress 行・空行・余分な空白が残らないこと。
- [x] 3.2 非 TTY では Ratatui buffer を作らず、ANSI エスケープと bare CR を出さない。`cargo test ui` と `cargo run --quiet` の出力で確認すること。

## 4. 実起動確認

- [x] 4.1 実 TTY で起動し、実行開始行とシェルプロンプトが消えないことを確認する。
- [x] 4.2 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 5. 段階イベントとスピナー表示

- [x] 5.1 `StageEvent` の `Started` / `Finished` / `Failed` を追加し、OS 判定、runtime 取得、checksum、ZIP 展開、配置、yt-dlp 取得、version 確認が段階を発行する。`cargo test ui` で開始・完了・失敗が1回ずつ発行されること。
- [x] 5.2 `Progress` 描画を Ratatui `Buffer` の1行スピナーへ置き換え、`Terminal` / backend / `clear()` / raw mode / alternate screen を削除する。`grep` で残っていないこと。
- [x] 5.3 UI が `Started` でスピナーを開始し、`Finished` / `Failed` で確定行を1回だけ出力する。`cargo test ui` で重複出力とスピナー残留がないこと。
- [x] 5.4 非 TTY でスピナーを作らず、段階行と最終結果だけを出力する。`cargo run --quiet` で ANSI エスケープと bare CR がないこと。
- [x] 5.5 実 TTY で再ダウンロードから起動し、実行開始行・シェルプロンプトが残り、スピナーが停止し、 progress / 空行が最終画面に残らないことを確認する。
- [x] 5.6 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 6. Ratatui パネル全体のモダン化

- [x] 6.1 `render_panel_buffer()` を追加し、`Block` / `Borders` / `Paragraph` / `Style` で段階一覧・スピナー・状態を1つの Ratatui buffer に描画する。`cargo test ui` で枠・段階名・スピナーを確認すること。
- [x] 6.2 パネル更新を ANSI カーソル移動で行い、移動範囲をパネル内だけに限定する。`Terminal` / backend / raw mode / alternate screen / `Terminal::clear()` を使わず、実行開始行を変更しないことを test で確認する。
- [x] 6.3 `Started` / `Finished` / `Failed` がパネルの該当段階状態とスピナーを更新する。`cargo test ui` で状態遷移と重複描画がないこと。
- [x] 6.4 完了時にスピナーを確定表示へ置き換え、パネル直下から最終結果を改行付きで出力する。`cargo test ui` で progress / 空行 / 余分な空白が残らないこと。
- [x] 6.5 非 TTY ではパネルと ANSI を使わず、段階行と最終結果だけを出力する。`cargo run --quiet` で ANSI エスケープと bare CR がないこと。
- [x] 6.6 実 TTY で起動し、実行開始行とシェルプロンプトが残り、パネルがモダンに表示され、完了後にスピナーが残らないことを確認する。
- [x] 6.7 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 7. 統一 Ratatui パネルと Result セクション

- [x] 7.1 `render_panel_buffer()` を2セクション構成へ拡張し、`Progress` と `Result` の見出し・段階一覧・ラベル付き結果を1つの Ratatui buffer に描画する。`cargo test ui` で見出し・段階名・ラベルを確認すること。
- [x] 7.2 パネル高さを Result 行数に応じて動的にし、ANSI カーソル移動をパネル内だけに限定する。`Terminal` / backend / raw mode / alternate screen / `Terminal::clear()` を使わず、実行開始行を変更しないことを test で確認する。
- [x] 7.3 bootstrap の最終行を Result データとして保持し、platform、runtime directory、各ツール版をラベル整列で表示する。長い値はパネル幅へ切り詰める。`cargo test ui` で1回だけ描画されること。
- [x] 7.4 完了時にスピナーを確定表示へ置き換え、Result を含む最終パネルを1回描画してからカーソルをパネル直下へ進める。`cargo test ui` で progress / 空行 / 余分な空白が残らないこと。
- [x] 7.5 非 TTY ではパネルと ANSI を使わず、段階行と最終結果だけを出力する。`cargo run --quiet` で ANSI エスケープと bare CR がないこと。
- [x] 7.6 実 TTY で起動し、実行開始行とシェルプロンプトが残り、`Progress` と `Result` を含むパネルが美しく表示され、完了後にスピナーが残らないことを確認する。
- [x] 7.7 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 8. ダッシュボード風デザイン

- [x] 8.1 パネルを角丸枠 `╭ ╮ ╰ ╯` とセクション区切り `├ ┤` の4領域（バナー / `Progress` / `Result` / `Summary`）へ拡張し、幅を64にする。`cargo test ui` でバナー・各見出し・区切りを確認すること。
- [x] 8.2 記号を UTF-8 規格内で統一する。braille スピナー、成功 `✓`、失敗 `✗`、待機 `·`、完了 `●`、段階の `done` バッジを使い、絵文字・独自グリフを使わないこと。
- [x] 8.3 配色を統一する。シアンの見出しと枠、グリーンの成功、イエローの実行中、レッドの失敗、グレーの補助情報、ボールド見出しを ANSI SGR で出力する。`cargo test ui` で色コードとクリアシーケンス不在を確認すること。
- [x] 8.4 左右1文字の余白とラベル固定幅整列を適用し、長い値をパスは末尾・それ以外は先頭を残して切り詰める。`cargo test ui` で各行が幅64に収まること。
- [x] 8.5 `Summary` に完了状態（`READY` / `FAILED`）、段階数、経過時間を表示する。経過時間は `run()` 開始から確定までとし、完了時に1回だけ生成して描画すること。
- [x] 8.6 非 TTY ではパネルと ANSI を使わず、段階行と最終結果だけを出力する。`cargo run --quiet` で ANSI エスケープと bare CR がないこと。
- [x] 8.7 実 TTY で起動し、実行開始行とシェルプロンプトが残り、ダッシュボード風パネルが美しく表示され、完了後にスピナーが残らないことを確認する。
- [x] 8.8 `cargo fmt --check`、`cargo build`、`cargo test` を連続実行し、すべて終了コード 0 であること。

## 9. スキップ段階の表示修正

- [x] 9.1 完了時に未着手の段階を `skip` として確定し、`↷` と `skip` バッジを表示する。`cargo test ui` で `wait` が残らないこと。
- [x] 9.2 `Summary` の完了段階数にスキップ段階を算入し、スキップ数を表示する。`cargo test ui` で `7/7 stages` と `5 skipped` を確認すること。
- [x] 9.3 実 TTY で最新状態から起動し、スキップ段階が `skip` 表示になり、プロンプトが残ることを確認する。

## 10. バッジ・アクセント・メーター

- [x] 10.1 ステータスバッジを背景色付きブロックへ変更し、ANSI SGR に背景色を追加する。`cargo test ui` で背景色コードと SGR のみであることを確認すること。
- [x] 10.2 `Progress` 行に `▎` アクセント、Result 行に `→ ` ガイド記号を追加する。`cargo test ui` で各行が幅64に収まること。
- [x] 10.3 `Summary` に `▰` / `▱` の段階メーターを追加する。`cargo test ui` で完了数だけ埋まること。
- [x] 10.4 実 TTY で起動し、背景色バッジ・アクセント・メーターが美しく表示され、開始行とプロンプトが残ることを確認する。

## 11. 横幅拡張とパネル全体の背景色

- [x] 11.1 パネル幅を 96 に広げ、Result の値が見切れずに収まること。FFmpeg / ffprobe の ` Copyright` 以降は表示から省く。`cargo test ui` で省略記号と Copyright が残らないこと。
- [x] 11.2 パネル全体のセルに 24bit 背景色を適用し、バッジの背景色は維持する。`cargo test ui` で全行に背景 SGR があり、緑バッジも残ること。
- [x] 11.3 実 TTY で起動し、横幅・背景色・Result の見切れなし・開始行とプロンプトの保持を確認する。

## 12. 背景色時のコントラスト改善

- [x] 12.1 背景を `Rgb(16, 18, 28)` にし、補助情報を `\x1b[37m`、枠と見出しを `LightCyan`、状態記号を明るい色へ変更する。`cargo test ui` で背景 SGR と明るい色コードを確認すること。
- [x] 12.2 実 TTY でグレー文字と枠線が見やすく、全体のコントラストが取れていることを確認する。

## 13. 白い二重線枠とコントラスト色

- [x] 13.1 枠と区切りを白の二重線 `╔ ╗ ╚ ╝ ╠ ╣ ═` に変更し、見出しを明るいゴールド、本文の値を白にする。青系の文字色を削除する。`cargo test ui` で白枠とゴールド見出しを確認すること。
- [x] 13.2 実 TTY で枠線と文字が暗い背景に対して見やすく、全体が統一されていることを確認する。

## 14. 白と水色の階層の復活

- [x] 14.1 白い二重線枠とゴールド見出しは維持し、値と `→ ` ガイド記号を明るい水色 `\x1b[96m` に戻す。`cargo test ui` で白・ゴールド・水色の3色を確認すること。
- [x] 14.2 実 TTY で白と水色の階層が見え、全体のコントラストと統一感を確認する。

## 15. 値の色をマゼンタへ変更

- [x] 15.1 値と `→ ` ガイド記号の色を 24bit `Rgb(255, 140, 220)` のマゼンタへ変更する。`cargo test ui` で `\x1b[38;2;255;140;220m` を確認すること。
- [x] 15.2 実 TTY でマゼンタが白枠・ゴールド見出しと好対照で、開始行・プロンプトも残ることを確認する。

## Workflow follow-up

- レビュー後に `openspec verify` で実装を確認し、承認されてから change を archive する。
- push は明示的な依頼があるまで行わない。
