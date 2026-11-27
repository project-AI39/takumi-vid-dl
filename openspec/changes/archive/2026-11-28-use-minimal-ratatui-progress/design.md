# Design

## Context

統一パネルで開始行・プロンプト・段階・結果は揃ったが、見た目はまだ CLI の枠線に留まっている。UTF-8 規格内の記号だけを使い、バナー・配色・サマリー・余白を加えて、CLI でありながら CLI に見えないモダンなダッシュボード風の画面を実現する。実行開始行、シェルプロンプト、端末モードは変更しない。動機と範囲は `proposal.md`、振る舞いは spec delta を参照する。

## Goals / Non-Goals

**Goals:**

- 1つの Ratatui パネルにバナー / `Progress` / `Result` / `Summary` を表示する。
- UTF-8 規格内の角丸枠・区切り・記号と、役割ごとの配色で視覚的階層を作る。
- パネル幅 96、左右1文字の余白、ラベル固定幅整列で余白を整える。
- パネル全体に独自の背景色を付け、ターミナル背景に依存しない統一感を出す。
- パネル高さをコンテンツに応じて動的にする。
- 実行開始行とシェルプロンプトを残す。

**Non-Goals:**

- `Terminal` / backend / raw mode / alternate screen / `Terminal::clear()`。
- 全画面クリア、スクロールバックの消去、実行開始行の上書き。
- フルスクリーン TUI、キー操作、パーセント表示。
- UTF-8 規格外の独自グリフ、絵文字。

## Decisions

### 1. パネルを4領域構成にする

```text
╭─ TAKUMI VID DL ────────────────────────────────────────────────╮
│   portable runtime bootstrap                          v0.1.0   │
├─ Progress ──────────────────────────────────────────────────────┤
│  ✓  OS detection                                         done  │
│  ✓  Runtime download                                     done  │
│  ✓  Runtime checksum                                     done  │
│  ✓  Runtime extract                                      done  │
│  ✓  Runtime install                                      done  │
│  ✓  yt-dlp download                                      done  │
│  ✓  Version check                                        done  │
├─ Result ────────────────────────────────────────────────────────┤
│  Platform       windows-x64                                    │
│  Runtime        …\.takumi-vid-dl\runtime                       │
│  Node.js        v26.13.1                                       │
│  FFmpeg         ffmpeg version n9.0.2-982-…                    │
│  ffprobe        ffprobe version n9.0.2-982-…                   │
│  yt-dlp         2026.11.24.232653                              │
├─ Summary ───────────────────────────────────────────────────────┤
│  ● READY   7/7 stages   elapsed 1.2s                           │
╰─────────────────────────────────────────────────────────────────╯
```

`Block` / `Borders` で角丸外枠を描き、`Line` / `Span` / `Style` で見出し、記号、ラベルを整列させる。区切り行 `├ ┤` で領域を分け、Result の長い値はパネル幅に合わせて切り詰める。

### 2. Ratatui は Buffer だけに使う

Ratatui widget を `Buffer` に render し、cell の text と style を ANSI 付き文字列として stdout へ書き出す。`Terminal` / `CrosstermBackend` は使わない。

代替案は `CrosstermBackend` で間接描画する方法だった。実行開始行とプロンプトを消す原因になるため不採用。

### 3. 記号と配色を統一する

```text
spinner  ⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏   yellow + bold
success  ✓                          green
failure  ✗                          red
pending  ·                          gray
ready    ●                          green   (READY)
                                    red     (FAILED)
frame    ╭ ╮ ╰ ╯ ├ ┤ ─             cyan
header   Progress / Result / Summary cyan + bold
```

すべて Unicode の BOX Drawing / Miscellaneous Technical / Dingbats に含まれる1文字幅記号を使う。絵文字や独自合成グリフは使わない。

### 4. パネル高さは動的にする

```text
height = 2 + BANNER_LINES
       + 1 + STAGE_COUNT
       + (finished ? 1 + RESULT_LINE_COUNT : 0)
       + (finished ? 1 + 1 : 0)   // Summary divider + line
```

更新時は現在のパネル高さ分だけ ANSI でカーソルを上へ戻し、パネル行だけを書き直す。実行開始行より上へは戻らない。全画面クリアは使わない。進行中は Result / Summary を出さないため、完了時にパネルが縦に伸びる。

### 5. 完了時に Result と Summary を一度だけ生成する

bootstrap の最終行を `Result` データとして保持し、全段階完了後に最終パネルを1回確定描画する。スピナーは確定記号へ置き換える。経過時間は `run()` 開始時から確定時までの `Duration` を使い、秒小数1桁で表示する。カーソルはパネル直下へ進め、その後にシェルプロンプトが表示される。

### 6. 未着手の段階は skip として確定する

ダウンロードがスキップされると runtime / yt-dlp の段階イベントは発行されない。完了時に `Snapshot::settle()` を呼び、未着手またはイベント未到達の段階を `Skipped` へ変換する。記号は `↷`、バッジは `skip` とし、完了段階数に算入する。これにより `wait` が残って処理が止まったように見えることを防ぐ。

### 7. 非 TTY はパネルなし

`stdout().is_terminal()` が false のときは Ratatui buffer と ANSI を使わず、段階行と最終結果だけを出力する。

### 8. バッジ・アクセント・メーター

ステータスバッジは前後に空白を入れた背景色付きのブロックにする（done は黒字/緑背景、running は黒字/黄背景、error は白字/赤背景、skip は白字/灰背景）。`Progress` 行の先頭には状態と同色の `▎` を置き、Result 行は `→ ` で値を導く。`Summary` には完了段階数に応じて `▰` / `▱` を並べたメーターを置く。いずれも UTF-8 規格内の1文字幅記号と ANSI SGR だけで表現する。

### 9. 背景色と横幅

パネル幅を 96 に広げ、Result の値が見切れないようにする。FFmpeg / ffprobe の値は ` Copyright` 以降を表示から省き、バージョン部分を完全に見せる。パネル全体のセルに `Color::Rgb(16, 18, 28)` の背景を適用し、ANSI の 24bit 背景 SGR で出力する。バッジなど既に背景色を持つセルは上書きしない。暗い背景に対して補助情報は `Color::Gray` を `\x1b[37m`、見出しは `Color::LightYellow` を `\x1b[93m`、枠と区切りは白 `\x1b[97m` の二重線 `╔ ╗ ╚ ╝ ╠ ╣ ═`、本文の値とガイド記号は `Color::Rgb(255, 140, 220)` の 24bit マゼンタ `\x1b[38;2;255;140;220m` で描画し、白い枠・白いラベルとの階層を作る。状態記号は明るい緑・黄・赤でコントラストを保つ。

### 10. テスト

- パネルにバナー、`Progress`、`Result`、`Summary` と各記号が含まれることを確認する。
- 色付けが ANSI の SGR のみで、クリアシーケンスが含まれないことを確認する。
- ANSI 出力がパネル行だけを書き換え、prompt 相当の先頭行を変更しないことを確認する。
- `Started` / `Finished` / `Failed` でパネル状態と記号が更新されることを確認する。
- 完了時にスピナーが残らず、Result / Summary が1回だけ描画されることを確認する。
- 非 TTY で ANSI が出ないことを確認する。

## Risks / Trade-offs

- [パネルが高くなる] → 固定幅 64、必要最小限の Result 行と Summary 1行だけに留める。
- [長い値が切れる] → パスは末尾、それ以外は先頭を残して切り詰める。
- [ANSI が端末によって違和感を出す] → パネル内の SGR と移動だけに限定する。
- [実行開始行が上書きされる] → カーソルをパネル上端まで戻し、それ以上上へ移動しない。

## Migration Plan

`src/ui.rs` のパネル描画を4領域構成へ拡張し、記号・配色・余白を統一する。`http.rs` / `runtime.rs` / `ytdlp.rs` / `bootstrap.rs` のイベント発行は維持する。`cargo test` と実起動で開始行・プロンプト・バナー・Result・Summary を確認する。ロールバックはコードを前の commit に戻すこと。

## Open Questions

なし。
