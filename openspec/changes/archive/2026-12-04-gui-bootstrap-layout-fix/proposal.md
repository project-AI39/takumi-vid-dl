# Proposal

## Why

Bootstrap 画面がまだ1ページに収まらず、スクロールが発生している。また "次へ" ボタンが画面に表示されていない（レイアウトオーバーフローで画面外に出ている可能性）。

## What Changes

- Bootstrap 画面のレイアウトを画面サイズに収まるように再設計（コンパクト化、内部スクロールの適切な配置）
- "次へ" ボタンを常に画面内に表示
- 演出（confetti 等）の完全削除確認

## Capabilities

### Modified Capabilities

- `gui-wizard`: Bootstrap 画面の SPA 化修正

## Impact

- `frontend/src/Bootstrap.svelte`（レイアウト修正）
- `frontend/src/App.svelte`（必要に応じて）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-layout-fix\proposal.md