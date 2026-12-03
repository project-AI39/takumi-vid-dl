# Spec Delta

## MODIFIED Requirements

### Requirement: フロントエンドの技術スタック

フロントエンドは Svelte 5 + Vite + Tailwind CSS 4 + shadcn-svelte で構築しなければならない (SHALL)。アイコンは Lucide (`@lucide/svelte`) を使用しなければならない (SHALL)。UI コンポーネントは shadcn-svelte (Bits UI ベース) を使用しなければならない (SHALL)。全画面で統一されたデザインシステムを使用しなければならない (SHALL)。

#### Scenario: 技術スタック

- **WHEN** フロントエンドがビルドされる
- **THEN** Svelte 5 / Vite / Tailwind 4 / shadcn-svelte が使用される

#### Scenario: デザイン統一

- **WHEN** 任意の画面が表示される
- **THEN** shadcn-svelte コンポーネント + インディゴアクセント + OS 連動ダークモードが適用される
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-unified-modern-design\specs\gui-wizard\spec.md