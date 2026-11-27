# Proposal

## Why

Ratatui による端末描画がシェルプロンプトや最終行を上書きし、`Bootstrappingplatform:` や `Node.js: ...i-vid-dl...` のように出力が連結・欠損した。CLI としては、全画面制御や widget を使わず、通常の行出力だけに戻す必要がある。

さらに再ダウンロード時に、最後の `Progress` が描画される前にタスク完了が選ばれ、progress が `79%` で止まって見える問題が発生した。完了イベントと progress イベントの競合を解消する必要がある。

## What Changes

- Ratatui と crossterm の依存を削除し、`src/ui.rs` から widget / backend / Terminal / Frame を全廃止する。
- 進捗は `\r` で1行を書き換えるだけのテキスト progress bar（`[#####-----] 50%` など）にする。
- 全画面制御、ANSI 色、追加のカーソル移動、raw mode、alternate screen は行わない。
- 溜まったイベントをまとめ、表示文字列が変わったときだけ1行を書き換える。
- 取得完了時は progress 行をクリアし、最終結果を通常の行として改行付きで出力する。シェルプロンプトと連結させない。
- `download_stream()` の最後に `received == total` の完了 Progress を明示的に送る。
- タスク完了時もチャネルに残った Progress / Stage イベントをすべて drain してから progress 行をクリアし、最後の表示値を取りこぼさない。
- clear 時に progress 行の幅だけを埋め、最終行はその行を上書きして表示する。余分な空白が残らず、main は同じ行を二重出力しない。
- 非 TTY 環境は progress 行を出さず、最終結果だけを行出力する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `cli-progress-display`: コンパクトな進捗画面、更新タイミング、状態表示、端末復元の各 requirement を、Ratatui を使わない行出力契約へ変更する。

## Impact

- `src/ui.rs`: Ratatui 由来の型・描画・TestBackend を削除し、`std::io::Write` ベースの行 writer に置き換える。
- `Cargo.toml`: `ratatui` と `crossterm` を削除する。
- `src/bootstrap.rs`: 段階イベントは維持し、最終行の改行出力を確認する。
- `openspec/specs/cli-progress-display/spec.md`: 新しい表示契約へ更新される。
