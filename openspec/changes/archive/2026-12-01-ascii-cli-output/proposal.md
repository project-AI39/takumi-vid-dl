# Proposal

## Why

引数を付けて起動したときの TTY 表示は Ratatui のコンパクトパネルに依存しており、24bit 色・ボックス罫線・braille スピナー・幅144固定・カーソルを上へ戻す上書き描画を使うため、端末やロケールによって文字化けやレイアウト崩れが発生した。UTF-8 環境を主前提としつつ、ASCII しか扱えない環境でも文字化けを極限まで減らすため、アプリ側の表示を ASCII の追記行のみへ変更する。

## What Changes

- 引数あり起動の TTY 表示を、Ratatui パネル（ANSI 色／罫線／特殊記号／スピナー／カーソル上書き）から追記行のみの出力へ変更する。
- アプリ側のマーカーとラベルを ASCII に統一する（`[OK]` / `[ERROR]` / `OK` / `WARN` / `ERROR`）。
- yt-dlp の出力行は UTF-8 仕様のまま変更しない。ユーザーが渡した引数とそのマスキング処理も変更しない。
- 引数なし TTY のフル画面 UI、および非 TTY の行出力は現状を維持する。
- 既存のパネル描画コードは削除せず残置し、描画ルートだけを停止する。後から元の表示へ戻せる状態を保つ。
- 表示形式は変わるが、終了コード、引数の渡し方、bootstrap / download の処理順序は変更しない。

## Capabilities

### New Capabilities

- なし

### Modified Capabilities

- `cli-progress-display`: 引数あり TTY の表示契約を Ratatui パネルから ASCII 追記行へ変更する。色、罫線、特殊グリフ、スピナー、再描画に関する要求を撤廃または置換する。

## Impact

- `src/ui.rs`: `ui::run` を常に追記行ルートへ接続し、ダウンロード結果ラベルを ASCII 化する。`render_panel` / `PanelWriter` / `render.rs` は残置する。
- `README.md`: ダウンロード時の表示に関する説明を ASCII 追記行へ更新する。
- 依存クレートの追加・削除はなし（ratatui は残置）。
