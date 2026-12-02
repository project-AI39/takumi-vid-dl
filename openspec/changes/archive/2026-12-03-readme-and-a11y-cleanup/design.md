# Design

## Context

See `proposal.md` - Why. README が古い CLI バイナリの使い方を中心に書かれており、Tauri GUI が primary entry point になった現在の構成と乖離している。

## Goals / Non-Goals

**Goals:**
- README を Tauri GUI を primary entry point として書き直す。
- a11y 警告を解消する (label の for 属性、overlay div の role/tabindex)。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- Rust/JS ロジックの変更。

## Decisions

### D1: README の構成

1. 概要 (Tauri GUI が primary, CLI は args present 時)
2. インストール/ビルド (3 モード)
3. 使い方 (GUI / CLI)
4. 開発 (npm run dev / tauri:dev / build:debug / build:release)

### D2: a11y 修正

- `label` に `for` 属性を追加 (input の id と紐付け)。
- overlay div に `role="button"` + `tabindex="0"` + `onkeydown` を追加 (既に Options.svelte に追加済み)。

## Risks / Trade-offs

- [README の記述が古くなる] → 今後の change で README を更新する運用を維持。

## Open Questions

なし。