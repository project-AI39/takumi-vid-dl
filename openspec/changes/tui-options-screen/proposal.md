# Proposal

## Why

フル画面 TUI の `OPTIONS` 画面は現在「（仮画面）」だけで、yt-dlp のオプションを対話的に選べない。さらにこの画面が全画面の中で最も情報量が多いため、ここを先に実装してキャンバスの最適寸法を確定させたい。

## What Changes

- bootstrap 済みの yt-dlp に `--help` を実行し、オプション一覧と説明を実行時にパースする
- 左側に縦スクロール可能なオプション一覧（10行表示＋スクロールバー）を表示する
- 右側に選択中オプションの名前・メタ変数・説明を表示する
- 一覧でオプションを選択すると、下部の入力欄へフラグとプレースホルダを挿入し、プレースホルダを選択状態にする
- 下部に実行コマンドのプレビューと編集可能な入力欄を置く
- フォーカスは Tab とマウスクリックで一覧／入力欄を切り替える
- 一覧では ↑↓ / j k でスクロール、Enter で挿入、Esc で前画面へ戻る。入力欄では文字編集と Enter でトークン確定を行い、Esc で一覧へ戻る。q は一覧フォーカス時のみ終了し、Ctrl-C は常に終了する
- この画面の必要寸法からキャンバス定数を更新する

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

- `tui-wizard`: オプション一覧の取得、一覧／説明／コマンド／入力の表示、挿入挙動、フォーカス操作、キャンバス寸法を requirement に追加する

## Impact

- `src/ui/tui/options.rs`（新規）: `--help` パーサ、一覧状態、描画、キー操作
- `src/ui/tui/options/tests.rs`（新規）: `TestBackend` とパースの unit test
- `src/ui/tui.rs`: `Options` 画面の接続、フォーカス状態、キャンバス定数の更新
- `src/app.rs`: yt-dlp 実行ファイルパスを TUI へ渡す
- `openspec/specs/tui-wizard/spec.md`: オプション画面の契約を更新する
- bootstrap / download ロジックと既存 compact panel は変更しない
