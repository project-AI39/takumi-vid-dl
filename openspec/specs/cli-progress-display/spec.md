# cli-progress-display Specification

## Purpose

CLI の起動処理を、フルスクリーンではない小さな端末画面で状態行・進捗バー・簡潔なログとして表示する。長時間の取得中も画面が止まって見えないように継続的に更新する。

## Requirements

### Requirement: コンパクトな進捗画面

システムは起動処理中、標準出力への通常の行出力だけで status と progress を表示しなければならない（SHALL）。progress は `[#####-----] 50%` のような1行テキストとし、取得処理中のみ表示すればよい。全画面描画、widget、ANSI 色、追加のカーソル移動、raw mode、alternate screen を使ってはならない（SHALL NOT）。

#### Scenario: 起動直後の表示

- **WHEN** CLI を引数なしで起動する
- **THEN** status が通常の行として表示され、全画面領域や余分な領域が表示されない

#### Scenario: 取得中の表示

- **WHEN** runtime ZIP の取得が始まる
- **THEN** 1行のテキスト progress bar が label と整数パーセントを表示する

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** progress 行を出さず、結果だけを行出力する

### Requirement: 取得中の継続的な更新

システムは溜まった段階・progress・log イベントをまとめてから表示文字列を生成しなければならない（SHALL）。表示文字列が前回と異なるときだけ1行を再描画し、同じ内容の再描画を行ってはならない（SHALL NOT）。progress は表示単位に丸め、微小なバイト変化ごとに再描画してはならない（SHALL NOT）。固定間隔の定期再描画も行ってはならない（SHALL NOT）。ダウンロード完了時は `received == total` の完了 Progress を送らなければならない（SHALL）。タスク完了時に未処理イベントが残っていても、最後の表示値を取りこぼしてはならない（SHALL NOT）。

#### Scenario: 大きな ZIP の取得

- **WHEN** progress イベントが継続して届く
- **THEN** 表示値が変わったときだけ progress 行が更新され、同じ値の再描画は行われない

#### Scenario: 同じ表示値の progress

- **WHEN** 複数 progress イベントが同じ表示値になる
- **THEN** progress 行の再描画は1回だけ行われる

#### Scenario: 表示内容の変化

- **WHEN** まとめたイベントで status または progress の表示文字列が変わる
- **THEN** 変化した行が1回だけ再描画される

#### Scenario: イベント待ち

- **WHEN** 新しい段階も progress も届かない
- **THEN** 追加の再描画は行われない

#### Scenario: 完了時の最終 Progress

- **WHEN** ダウンロードが完了する
- **THEN** `received` が `total` と一致する 100% の progress 行が1回描画される

#### Scenario: タスク完了時の残イベント

- **WHEN** タスク完了と未処理の Progress が同時に存在する
- **THEN** 未処理イベントをすべて適用してから progress 行をクリアし、最後の表示値が欠けない

### Requirement: 状態と結果の表示

システムは現在の段階名と、実行中・成功・失敗のいずれかを1行の status で表示しなければならない（SHALL）。失敗時は段階名と理由を同じ行に表示する。最終結果は progress 行をクリアした後に通常の行として表示しなければならない（SHALL）。

#### Scenario: yt-dlp 取得の失敗

- **WHEN** yt-dlp の取得が失敗する
- **THEN** status に yt-dlp と失敗理由が1行で表示される

#### Scenario: 最終行の出力

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 最終結果が改行付きの通常の行として出力される

### Requirement: 終了時の端末復元

システムは起動処理中に端末モードを変更してはならない（SHALL NOT）。完了時は未処理イベントを drain し、progress 行を最終行で上書きしてから改行しなければならない（SHALL）。最後の出力を改行で終わらせ、シェルプロンプトが出力と連結してはならない（SHALL NOT）。余分な空白を残してはならない（SHALL NOT）。

#### Scenario: 正常終了後

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** progress 行は残らず、最終結果が改行付きで出力される

#### Scenario: プロンプトの保持

- **WHEN** 実行が終了してシェルに戻る
- **THEN** シェルプロンプトが最終行と連結せず、そのまま表示される

#### Scenario: 余分な空白の除去

- **WHEN** progress 行が最終行より長い
- **THEN** 最終行が progress 行を上書きし、行末に余分な空白が残らない
