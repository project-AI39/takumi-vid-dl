# Proposal

前提: `download-output-display` が archive 済みで、Command / Download / Result は `DownloadLines` の `writeln!` で出力されている。spec 5件 / 37 requirements、unit 114件を基準とする。

## Why

bootstrap は ratatui の `Buffer` を使った二重枠のダッシュボード風パネルで表示されるが、Command / Download / Result は bootstrap 完了後に `drop(tx)` して UI task を終了させ、`DownloadLines` が端末へ直接書き足している。そのため yt-dlp の行は素のままで、パネルと見た目が一致しない。

yt-dlp の出力は長くなり得るため、TTY では末尾10行だけを固定エリアで更新したい。一方、パイプやリダイレクト先では情報を失わないよう全行を残す必要がある。

## What Changes

- `ProgressState` にダウンロード表示状態（Command の折り返し行、末尾10行のログ、stderr 行数、Result ラベル）を追加する
- `app.rs` は `drop(tx)` をダウンロード完了まで遅らせ、`DownloadRunner` のイベントと行を同じ watch チャネルへ流す
- `LineSink` の実装を「端末へ書く」から「状態へ push する」に変更し、UI task が `render_panel` で Command / Download / Result を描画する
- Download エリアは常に10行分を確保し、空行でパディングする。 yt-dlp の行は到着順に末尾へ追加し、古い行から捨てる
- ANSI エスケープと bare CR は状態へ入れる前に除去する
- Non-TTY ではパネルを出さず、Command / Download / Result を従来どおり通常行として出力する。Download は全行を出力し、10行に丸めない
- Result の判定（`正常` / `問題あり（stderr N行）` / `エラー（exit code N）`）と、WARNING のみで exit 0 なら CLI も 0 という終了コード契約は維持する
- bootstrap の8段階集合、`Summary`、既存の色・バッジ・スピナーは変更しない
- raw mode、alternate screen、`Terminal::clear()`、全画面描画は使わない。既存の `PanelWriter` と同じカーソル戻しで再描画する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `video-download`: 出力を「書き足しの通常行」から「TTY はパネル内セクション、非 TTY は全行」へ変更する
- `cli-progress-display`: ダウンロード表示の再描画と10行固定エリアを許可し、パーセント表示禁止を bootstrap の進捗表示に限定する

## Impact

- 変更: `src/core/progress.rs` / `src/core/events.rs`（状態とイベント） / `src/ui.rs` / `src/ui/render.rs` / `src/app.rs` / `src/video.rs` / 各 tests / `README.md`
- spec delta: `openspec/changes/ratatui-download-sections/specs/video-download/spec.md` と `openspec/changes/ratatui-download-sections/specs/cli-progress-display/spec.md`
- 不変: bootstrap 8段階 / パネル意匠 / 終了コード契約 / 認証情報のマスク / argv の素通し
- 検証: 非 TTY の全行出力、TTY の10行固定表示、再描画時のプロンプト保持、実ダウンロード
