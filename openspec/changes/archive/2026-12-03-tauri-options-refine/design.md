# Design

## Context

See `proposal.md` - Why. 既存の Options.svelte は単純な overlay + scroll で実装されている。HTML モックアップはコマンドエリア + 2 ポップアップ (プリセット一覧 + 仮想スクロールテンプレート一覧) のレイアウトを示す。spec-level behavior change なし (skip_specs: true)。

## Goals / Non-Goals

**Goals:**
- HTML モックアップのレイアウトを Svelte 5 + Tailwind 4 で再現する。
- 仮想スクロール (1000 件、viewport ±2 バッファ、固定高さ 54px) をテンプレート一覧に実装する。
- オーバーレイ背景クリックでポップアップを閉じる。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- shadcn-svelte Dialog/ScrollArea の導入 (Tailwind で自作)。

## Decisions

### D1: 仮想スクロールの実装

Svelte 5 で `scrollTop` を bind し、表示範囲 ±2 件のバッファを計算して描画する。HTML モックアップのロジックを移植。`ITEM_HEIGHT = 54px`, `TOTAL_ITEMS = 1000`。

### D2: ポップアップの構造

単一の overlay div に 2 つの panel (preset / template) を配置し、`showPreset` / `showTemplate` フラグで表示/非表示を切り替える。HTML モックアップと同様。

### D3: 確定ボタンの挙動

確定ボタン押下で `closeAndInsert(text)` を呼び、コマンド textarea に追記してポップアップを閉じる。

## Risks / Trade-offs

- [仮想スクロールのパフォーマンス] → 1000 件でも DOM には ~10 件のみ描画。問題なし。
- [Tailwind 4 の互換性] → 既存の Tailwind 4 設定をそのまま使用。

## Open Questions

なし。