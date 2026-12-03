# Proposal

## Why

Bootstrap 画面に stray text `" path"> D:\mycode\takumi-vid-dl\frontend\src\Bootstrap.svelte` が表示されている。前回の write 操作でファイルパスがコンテンツに混入した。また、画面が1ページに収まっていない。

## What Changes

- Bootstrap.svelte 末尾の stray text（ファイルパス混入）を削除
- Bootstrap 画面のレイアウトを画面サイズに収まるように修正

## Capabilities

### Modified Capabilities

- `gui-wizard`: Bootstrap 画面の stray text 削除とレイアウト修正

## Impact

- `frontend/src/Bootstrap.svelte`（stray text 削除 + レイアウト修正）
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-stray-text-and-layout-fix\proposal.md