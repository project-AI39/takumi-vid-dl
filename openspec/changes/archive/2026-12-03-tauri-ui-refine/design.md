# Design

## Context

See `proposal.md` - Why. 現在の Options.svelte は `min-h-screen` + `p-6` + `max-w-3xl` + `h-[70vh]` で固定幅/高さが混在し、小さいウィンドウで左右に余白ができる。

## Goals / Non-Goals

**Goals:**
- `flex-1` と `min-h-0` で伸縮可能にする。
- ポップアップを `min(90vw, 800px)` × `min(80vh, 600px)` で制約する。
- フォントサイズ・パディングを `sm:` / `md:` / `lg:` で段階的に調整する。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- 他画面の実装。

## Decisions

### D1: レイアウト戦略

- メインコンテナ: `flex flex-col h-screen p-3 sm:p-4 md:p-6 gap-3 sm:gap-4`
- コマンドエリア: `flex-1 min-h-0 flex flex-col gap-2`
- textarea: `flex-1 min-h-[4rem] resize-none`
- ポップアップ: `w-full max-w-[min(90vw,800px)] h-[min(80vh,600px)]`

### D2: Tailwind 4 の min() 関数

Tailwind 4 では `max-w-[min(90vw,800px)]` のように任意値で `min()` を使える。

### D3: ダークモード (将来)

Phase 1 ではライトモードのみ。ダークモードは後続 change。

## Risks / Trade-offs

- [Tailwind 4 の min() サポート] → 任意値 `[...]` で CSS の `min()` が使えることを確認済み。

## Open Questions

なし。