# Design

## Context

- Bootstrap 画面は `h-screen overflow-hidden` だが、コンテンツが画面に収まっていない
- 2カラム grid（左: progress/runtime/status/next、右: steps）の左カラムが縦に長すぎる
- "次へ" ボタンが画面外に押し出されている

## Goals / Non-Goals

**Goals:**
- Bootstrap 画面が1ページに収まる
- "次へ" ボタンが常に表示される

**Non-Goals:**
- バックエンド変更
- 画面数の増減

## Decisions

### D1: 左カラムをコンパクト化

Progress/Runtime/Status を1つのカードに統合し、高さを削減。

### D2: "次へ" ボタンをフッター固定

画面下部に固定配置し、常に表示。

### D3: Steps を 2 カラムに縮小

8 stages を 2 カラム grid にし、高さを削減。

## Risks / Trade-offs

- [Risk] コンパクト化で情報が見づらくなる → Mitigation: ホバーで詳細表示

## Migration Plan

1. Bootstrap.svelte のレイアウトを修正
2. build + svelte-check 検証
3. tauri:dev smoke

## Open Questions

なし
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-layout-fix\design.md