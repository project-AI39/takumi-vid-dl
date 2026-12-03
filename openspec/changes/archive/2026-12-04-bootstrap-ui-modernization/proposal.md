# Proposal

## Why

Bootstrap 画面は ASCII マーカー (`✓`/`↷`/`✗`/`●`/`·`) と primitive なリスト表示で、進捗状況の視覚的階層が弱く、実行中のステージが分かりにくい。モダンなカード型 UI に置き換えて、preflight の進行状況と完了結果を一目で把握できるようにする。

## What Changes

- `Bootstrap.svelte` をカード型ステッパーに書き換え（8 ステージをアイコン付きタイムラインで表示、上部に線形プログレスバー、完了時に結果行をカードで表示）
- shadcn-svelte の `card` / `progress` / `badge` / `separator` / `scroll-area` コンポーネントを追加
- Lucide アイコン (`Loader2`, `Check`, `X`, `Minus`, `Circle`) でステータスを視覚化
- インディゴをアクセントカラーに採用、OS 連動ダークモードを維持
- bootstrap 完了時に大きなチェック + フェードイン演出、1.5s 後に自動遷移（既存挙動を維持）

## Capabilities

### New Capabilities

なし

### Modified Capabilities

なし（表示の見た目のみの変更であり、spec レベルの behavior は変更しない）

## Impact

- `frontend/src/Bootstrap.svelte`（全面書き換え）
- `frontend/src/lib/components/ui/{card,progress,badge,separator,scroll-area}/`（新規追加）
- `frontend/src/app.css`（テーマ変数の微調整のみ、任意）
- Rust / CLI / 他画面は変更なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\bootstrap-ui-modernization\proposal.md