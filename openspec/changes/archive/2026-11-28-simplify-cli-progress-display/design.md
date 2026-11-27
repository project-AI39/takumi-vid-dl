# Design

## Context

実行結果で `Bootstrappingplatform:` や `Node.js: ...i-vid-dl...` のように、シェルプロンプトと最終行が Ratatui の描画で上書きされた。widget / backend / Terminal による端末描画は CLI の行出力と競合するため、完全に廃止する。動機と範囲は `proposal.md`、振る舞いは spec delta を参照する。

## Goals / Non-Goals

**Goals:**

- Ratatui / crossterm を依存から削除する。
- `\r` による1行再描画だけの progress 表示を実現する。
- 完了時に progress 行を消し、最終結果を改行付きで出力する。
- unit test を `Vec<u8>` への書き込みで検証する。

**Non-Goals:**

- 全画面描画、widget、ANSI 色、raw mode、alternate screen。
- ダウンロード処理、checksum 検証、state 管理の変更。
- 現在の `Event` / `Stage` / `StageStatus` の設計変更。

## Decisions

### 1. 出力は `\r` と通常の行だけにする

```text
[####------] 40%<CR>      # 同じ行を上書き
[#####-----] 50%<CR>      # 表示値が変わったときだけ更新
<CR + spaces + CR>        # 完了時に progress 行をクリア
platform: windows-x64\n   # 最終結果は通常の行
```

`\r` で行頭に戻り、必要なら古い行より長い分を空白で埋める。ANSI エスケープ、別画面、追加のカーソル移動は使わない。最後の出力は必ず `\n` で終わらせる。

### 2. `LineProgress<W: Write>` を導入する

```text
LineProgress { writer: W, last_width: usize }
  write_line(&mut self, text: &str)
  clear(&mut self)
```

`ui::run()` は TTY のとき `stdout()` を writer に渡す。unit test は `Vec<u8>` を渡して出力内容を検証する。`flush()` は毎回呼び、progress が固まって見えないようにする。

### 3. 表示文字列の生成を純粋関数にする

`status_line(&Snapshot) -> String` と `progress_line(&Snapshot) -> Option<String>` を追加する。progress は整数パーセントと `[#####-----]` 形式のテキスト bar にする。微小なバイト増加では文字列が変わらないようにする。

`Event` → `Snapshot` の適用は既存の `apply_event()` を維持する。5段階一覧は表示しない。

### 4. 再描画は行差分でまとめる

`try_recv()` で溜まったイベントをまとめ、表示文字列を生成し、前回と同じなら `write_line()` を呼ばない。固定 tick は使わない。

タスク完了側が先に ready になっても、完了処理の前に `rx.try_recv()` を最後まで回して未処理イベントをすべて適用する。その後、最終行を progress 行の上に `\r` で書き、現在幅まで空白で埋めて改行する。`download_stream()` はループ後に `received == total` の完了 Progress を1回送る。これにより 79% のような中途表示が最終値として残らない。

`ui::run()` が最終行を表示するため、`src/main.rs` は返された行を再出力しない。

### 5. 非 TTY は progress を出さない

`stdout().is_terminal()` が false のときは `LineProgress` を使わず、イベントを捨てて最終行だけを返す。CI やリダイレクト出力が `\r` で汚れないようにする。

### 6. 依存とテストを整理する

- `Cargo.toml` から `ratatui` と `crossterm` を削除する。
- `src/ui.rs` から `Frame` / `Terminal` / `Gauge` / `Paragraph` / `TestBackend` を削除する。
- `Vec<u8>` に対して `\r` の使用、padding、clear、改行終端、ANSI 不在を検証する。
- 完了 Progress が 100% として1回だけ描画されることを検証する。
- タスク完了時に未処理 Progress が残っていても drain されることを検証する。
- 最終行が progress 行より短い場合でも行末に空白が残らないことを検証する。
- 実起動でシェルプロンプトが最終行と連結しないことを確認する。

## Risks / Trade-offs

- [古い行が残る] → 前回幅を記憶し、空白で埋めてから `\r` に戻す。
- [`\r` が非 TTY に混ざる] → `is_terminal()` で progress 表示を無効化する。
- [進捗が粗くなる] → 整数パーセント単位の表示に割り切り、再描画回数を優先する。
- [行が長すぎる] → 表示文字列を端末幅で切り詰めるが、ANSI は使わない。

## Migration Plan

`src/ui.rs` を `LineProgress` ベースへ書き換え、`Cargo.toml` から Ratatui / crossterm を削除する。`src/http.rs` に完了 Progress を追加し、`src/main.rs` の二重出力を整理する。`bootstrap.rs` の段階イベントは維持する。`cargo test` と実起動で最終行・プロンプトの表示を確認する。ロールバックはコードを前の commit に戻すこと。

## Open Questions

なし。
