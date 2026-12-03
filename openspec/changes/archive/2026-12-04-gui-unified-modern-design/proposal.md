# Proposal

## Why

各画面（Bootstrap, Options, Run, Execution）のデザインが統一されていない。Bootstrap はグラスモーフィズム + グラデーション、Options/Run/Execution は slate ベースの旧デザイン。統一されたモダンでスマートなデザインに生まれ変わらせる。

## What Changes

- 全画面を Windows 10 風のカチカチっとしたスマートでシンプルなモダンデザインに統一
- 過剰なマージン・padding を削除
- shadcn-svelte コンポーネントを全画面で統一使用
- カラーテーマをインディゴアクセント + OS 連動ダークモードに統一
- Bootstrap のグラスモーフィズム/グラデーションを廃止し、フラットなデザインに

## Capabilities

### Modified Capabilities

- `gui-wizard`: 全画面のデザイン統一

## Impact

- `frontend/src/App.svelte`
- `frontend/src/Bootstrap.svelte`
- `frontend/src/Options.svelte`
- `frontend/src/Run.svelte`
- `frontend/src/Execution.svelte`
- `frontend/src/app.css`（テーマ統一）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-unified-modern-design\proposal.md