# Proposal

## Why

フル画面 TUI の結果画面は現在「（仮画面）」とエラー文字だけを表示しており、bootstrap が何を終えたのか、どの runtime が使えるのかが分からない。ログ完了後に利用者が確認できる、読みやすい結果画面が必要である。

## What Changes

- 結果画面にピクセルアートの `READY` / `FAILED` を大きく表示する。成功は緑系、失敗は赤系の色を使う
- 8段階メーター、区切り線、連番、バッジ、統計ブロックなどの装飾を追加し、空き領域を埋める
- bootstrap の8段階をすべて表示する。各段階に状態マーク（✓ / ↷ / ✗ / –）と `done` / `skip` / `error` / `halt` のバッジを付け、失敗時は理由を表示する
- `Runtime` セクションに Platform / Runtime / Node.js / FFmpeg / ffprobe / yt-dlp の値をラベル付きで表示する。パスとバージョンは省略せず折り返して全文表示し、FFmpeg / ffprobe は ` Copyright` 以降を省く
- `Status` に完了段階数・スキップ数・経過時間を表示する
- 失敗時はエラー理由を結果画面内に表示する
- 下端の操作ボタン（Enter=次へ / Esc=戻る / q=終了）とマウスクリックを維持する
- 枠なし・全画面・2セル余白の既存の画面意匠を維持する

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `tui-wizard`: 結果画面の表示内容、段階と Runtime の情報、操作ボタンを requirement に追加する

## Impact

- `src/ui/tui.rs`: `RESULT` 画面の描画を仮表示から実際の結果表示へ差し替える
- `src/ui/tui/result.rs`（新規）: 結果画面の描画ロジック
- `src/ui/tui/result/tests.rs`（新規）: `TestBackend` での表示検証
- `openspec/specs/tui-wizard/spec.md`: 結果画面の契約を更新する
- `core::progress` / `startup` / `cli-foundation` の既存ロジックは変更しない
