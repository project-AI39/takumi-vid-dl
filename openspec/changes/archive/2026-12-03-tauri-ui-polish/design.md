# Design

## Context

See `proposal.md` - Why. 現在の Options.svelte は固定サイズ (w-full, h-32, max-w-3xl, h-[70vh]) で、小さいウィンドウでレイアウトが崩れる。

## Goals / Non-Goals

**Goals:**
- Tailwind responsive utilities (sm:, md:, lg:, xl:) で全コンポーネントを responsive にする。
- ポップアップを `min(800px, 90vw)` × `min(70vh, 600px)` で制約する。
- ダークモード対応 (Tailwind 4 の `dark:` variant + `prefers-color-scheme`)。
- shadcn-svelte の Card/Dialog/ScrollArea を導入してデザインを統一する。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- 他画面 (Logo/Result 等) の実装。

## Decisions

### D1: Responsive breakpoints

Tailwind 4 のデフォルト breakpoints (sm: 640px, md: 768px, lg: 1024px, xl: 1280px) を使用。モバイルファーストで設計。

### D2: shadcn-svelte Dialog

ポップアップを shadcn-svelte の `Dialog` コンポーネントに置き換え。`Dialog.Root`, `Dialog.Content`, `Dialog.Header`, `Dialog.Title` を使用。

### D3: ダークモード

`app.css` に `@custom-variant dark (&:is(.dark *))` を追加し、Tailwind の `dark:` variant を有効化。システム設定に連動。

## Risks / Trade-offs

- [shadcn-svelte Dialog の API] → bits-ui ベース。import パスを確認する必要がある。
- [Tailwind 4 の dark mode] → `@custom-variant` の設定が必要。

## Open Questions

なし。