# Design

## Context

- フロントエンドは Svelte 5 + Vite + Tailwind 4 + shadcn-svelte (Bits UI ベース) + Lucide (`@lucide/svelte`)。
- 既存 UI コンポーネントは `button` のみ。`card`/`progress`/`badge`/`separator`/`scroll-area` は未導入。
- Bootstrap 画面は `Bootstrap.svelte` 単一ファイル。進捗は `ProgressEvent` の Channel 経由で受信し、`stageStatus` (Record) と `resultRows` に格納。
- 8 ステージ固定 (`STAGES`)、完了率 = 完了ステージ数 / 8。
- OS 連動ダークモードは `@media (prefers-color-scheme: dark)` で CSS 変数を切替（`.dark` クラスは未使用）。維持する。

## Goals / Non-Goals

**Goals:**
- Bootstrap 画面をカード型ステッパーに置き換える
- shadcn-svelte の標準コンポーネントで視覚的階層を強化
- 既存のイベント処理・状態管理・自動遷移 (1.5s) を維持

**Non-Goals:**
- 他画面 (Options/Run/Execution) の UI 変更
- ダークモードの手動トグル
- Rust/CLI 側の変更
- shadcn テーマ全体の再設計（Bootstrap 画面に必要な範囲のみ）

## Decisions

### D1: shadcn-svelte コンポーネントの追加方法

`npx shadcn-svelte@latest add card progress badge separator scroll-area` を `frontend/` で実行し、`src/lib/components/ui/` 配下に生成する。手書きは避け、CLI 生成物をそのまま使用して shadcn 慣習に従う。

代替: 手書きコンポーネント。shadcn のスタイル/アクセシビリティを再実装するコストが高く、CLI 生成の方が一貫性を保てるため不採用。

### D2: ステータスアイコンのマッピング

| 状態 | Lucide アイコン | 色 |
|---|---|---|
| pending | `Circle` (outline) | muted |
| running | `Loader2` (animate-spin) | primary (インディゴ) |
| success | `Check` | green-600 |
| skipped | `SkipForward` または `Minus` | gray-400 |
| failed | `X` | red-600 |
| aborted | `Minus` | gray-400 |

### D3: レイアウト構成

```
+--------------------------------------------------+
|  Header: タイトル + サブタイトル                  |
+--------------------------------------------------+
|  Card: Progress                                  |
|   [████████░░░░░░] 6/8  (75%)                    |
+--------------------------------------------------+
|  Card: Preflight Steps (タイムライン)             |
|   ● os              success                      |
|   ✓ runtime dl      success                      |
|   ...                                            |
+--------------------------------------------------+
|  Card: Runtime Info (resultRows) [scroll-area]   |
+--------------------------------------------------+
|  Status: READY / FAILED + 経過時間 (fade-in)      |
+--------------------------------------------------+
```

- 単一カラム、`max-w-2xl` 中央配置。
- 各 Card は shadcn `Card`/`CardHeader`/`CardContent`。
- ステージ行は `flex items-center gap-3`、左にアイコン、中央にラベル、右に Badge でステータス。

### D4: プログレス計算

`completedCount = STAGES.filter(s => stageStatus[s] && stageStatus[s] !== 'pending' && stageStatus[s] !== 'running').length`。`progress = completedCount / STAGES.length * 100`。shadcn `Progress` に value を渡す。

### D5: 完了演出

- `finished` が true になったら、ステータス表示部分に `transition:fade` (Svelte の `fade`) でチェック/失敗アイコンをフェードイン。
- `setTimeout(() => dispatchEvent('bootstrap-done'), 1500)` は維持。

### D6: インディゴアクセント

shadcn の `--primary` をインディゴ系に調整。ただし `.dark` クラス未使用のため、`:root` の `--primary` を `oklch(0.55 0.22 264)` 系に変更、dark メディアクエリでも同様。影響範囲は全画面だが、他画面も Button の primary を使うため整合性が向上する。

代替: Bootstrap 画面のみスコープド CSS でインディゴを適用。他画面の primary と不整合になるため不採用。

## Risks / Trade-offs

- [Risk] shadcn CLI がネットワーク/バージョン依存で生成物が異なる → Mitigation: 生成後に `npm run build` と `svelte-check` で検証
- [Risk] `.dark` クラス未使用のためダークモードが OS 連動のみ → Mitigation: 現状維持（Non-Goal）
- [Risk] インディゴへの primary 変更が他画面の Button 色を変える → Mitigation: モダン化の一貫性として許容、必要なら後続 change で調整

## Migration Plan

1. `frontend/` で shadcn コンポーネントを追加
2. `Bootstrap.svelte` を書き換え
3. `app.css` の `--primary` をインディゴに調整
4. `npm run build` + `svelte-check` で検証
5. `tauri:dev` smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\bootstrap-ui-modernization\design.md