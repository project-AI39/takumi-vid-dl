# Design

## Context

- Bootstrap: グラスモーフィズム + グラデーション + インディゴアクセント
- Options: slate ベース + 色付きボタン
- Run: slate ベース + shadcn Button
- Execution: slate ベース + 独自スタイル

各画面のデザインがバラバラ。統一が必要。

## Goals / Non-Goals

**Goals:**
- Windows 10 風のフラットでカチカチっとしたスマートなデザイン
- 全画面で shadcn-svelte コンポーネント統一使用
- 過剰なマージン・padding を削除
- インディゴアクセント + OS 連動ダークモード

**Non-Goals:**
- バックエンド変更
- 画面数の増減
- アニメーションの追加

## Decisions

### D1: デザインシステム統一

- 背景: `bg-background`（白/ダーク）
- カード: shadcn `Card`（border, rounded-lg, shadow-sm）
- ボタン: shadcn `Button`（variant: default/secondary/outline/ghost）
- アクセント: インディゴ（`--primary`）
- 余白: 最小限（p-2, gap-2, space-y-2）

### D2: 各画面の修正方針

- **Bootstrap**: グラスモーフィズム → フラット Card。グラデーション → 単色。confetti 削除済み。
- **Options**: slate → bg-background。色付きボタン → shadcn Button。textarea を Card 内に。
- **Run**: slate → bg-background。入力欄を shadcn Input/Textarea に。
- **Execution**: slate → bg-background。ログエリアを Card 内に。

### D3: レイアウト統一

- 全画面: `h-screen flex flex-col` + `overflow-hidden`
- ヘッダー: `px-4 py-2 border-b` で統一
- コンテンツ: `flex-1 min-h-0` で残りを埋める
- フッター: `px-4 py-2 border-t` で統一

## Risks / Trade-offs

- [Risk] 大幅な変更で regression が起きる → Mitigation: build + svelte-check + smoke
- [Risk] デザインが地味になる → Mitigation: インディゴアクセントで統一感

## Migration Plan

1. app.css のテーマ統一（既にインディゴ化済み）
2. Bootstrap.svelte のフラット化
3. Options.svelte の shadcn 統一
4. Run.svelte の shadcn 統一
5. Execution.svelte の shadcn 統一
6. App.svelte のレイアウト統一
7. build + svelte-check + smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-unified-modern-design\design.md