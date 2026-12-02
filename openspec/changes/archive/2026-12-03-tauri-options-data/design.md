# Design

## Context

See `proposal.md` - Why. 既存の Options.svelte は fetch_ytdlp_help / load_templates の結果を表示するが、レイアウトが HTML モックアップと異なる。spec-level behavior change なし (skip_specs: true)。

## Goals / Non-Goals

**Goals:**
- オプション一覧を「1 行目: オプション名、2 行目以降: 詳細説明」の縦リストで表示する。
- テンプレート一覧を `.takumi-vid-dl/templates.txt` から読み込んで表示する。

**Non-Goals:**
- spec-level behavior change (skip_specs: true)。
- 仮想スクロール (tauri-options-refine で実装済み)。

## Decisions

### D1: オプション項目のレイアウト

HTML モックアップの `.list-row` / `.list-content` / `.list-title` / `.list-desc` 構造を Tailwind で再現。オプション名を太字、説明を小さくグレーで表示。

### D2: テンプレート表示

既存の load_templates command を使用。テンプレート一覧ポップアップに縦リストで表示。

## Risks / Trade-offs

- [yt-dlp --help のフォーマット変更] → parse_help が壊れる可能性。テストで検証。

## Open Questions

なし。