# Proposal

## Why

統一パネルで開始行・プロンプト・段階・結果は揃ったが、見た目はまだ「CLI の枠線」に留まっている。ユーザーは UTF-8 規格内の記号だけを使い、CLI でありながら CLI に見えないモダンなダッシュボード風の画面を求めている。ブランドバナー、記号と配色、サマリー、余白を加えて、起動処理を「魅せる」画面にしたい。

## What Changes

- 1つの Ratatui パネルを白い二重線枠 `╔ ╗ ╚ ╝` とセクション区切り `╠ ╣ ═` で構成し、バナー / `Progress` / `Result` / `Summary` の4領域を持たせる。
- UTF-8 規格内の記号のみ使用する。braille スピナー `⠋⠙⠹…`、成功 `✓`、失敗 `✗`、待機 `·`、完了 `●` を使う。
- シアンの見出し・枠、グリーンの成功、イエローの実行中、レッドの失敗、グレーの補助情報という配色と、ボールド見出しで階層を作る。
- バナーに `TAKUMI VID DL`、タグライン、バージョンを表示する。`Summary` に完了状態、段階数、経過時間を表示する。
- パネル幅を 96 に広げ、左右 1 文字のパディングとラベル整列で余白を整える。長い値はパネル幅へ収め、FFmpeg / ffprobe の Copyright 部分は表示から省いて見切れをなくす。
- パネル全体に独自の背景色を付け、ターミナルの背景色に依存しない統一されたカード状のデザインにする。バッジの背景色は維持する。
- パネル高さはバナー・Result 行数・Summary に応じて動的に決める。更新時はパネル内だけを ANSI カーソル移動で書き換える。
- `Terminal` / backend / raw mode / alternate screen / `Terminal::clear()` / 全画面クリアは使わない。
- 実行開始行とシェルプロンプトは消さず、完了後はパネル直下にプロンプトが来る。
- 非 TTY 環境では Ratatui パネルを使わず、段階行と最終結果だけを行出力する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `cli-progress-display`: 統一パネルをダッシュボード風の視覚デザイン（バナー・記号・配色・サマリー・余白）へ拡張する。

## Impact

- `Cargo.toml`: `ratatui` 依存は維持する。
- `src/ui.rs`: バナー / Summary 描画、角丸枠、色と記号の統一、動的高さの再計算、ANSI 範囲制御を追加する。
- `src/http.rs` / `src/runtime.rs` / `src/ytdlp.rs` / `src/bootstrap.rs`: 段階イベントと最終結果の受け渡しは維持する。
- `openspec/specs/cli-progress-display/spec.md`: ダッシュボード風デザインの契約へ更新される。
