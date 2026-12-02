# Design

## Context

See `proposal.md` - Why. Tauri foundation (`tauri-gui-foundation`) が完了し、`bootstrap` / `run_ytdlp` / `greet` commands と `progress` / `log` events が利用可能。Rust コア (`parse_help`, `fetch_help`, `OptionEntry`, `OptionsState`) は `src/ui/tui/options.rs` (git 履歴) から `src/` に移植済みではない — Tauri では Svelte 側で同等のロジックを再実装するか、Rust command で parse 結果を返す。

## Goals / Non-Goals

**Goals:**
- Svelte 5 で Options ページを実装し、yt-dlp オプション一覧 + テンプレート一覧 + コマンドビルダーを提供する。
- Tauri command `fetch_ytdlp_help` で parse 済みオプション一覧を返す。
- Tauri command `load_templates` で `app_root/templates.txt` を読み込む。

**Non-Goals:**
- 他 4 画面 (Logo/Result/OutputDir/Urls/Run) は後続 change。
- 仮想スクロール 1000 件は後続 (Phase 1 では通常スクロール)。
- オプション挿入のプレースホルダ選択状態は Svelte 側で実装 (Rust に依存しない)。

## Decisions

### D1: オプション一覧の取得方法

`fetch_ytdlp_help` command が `yt-dlp --help` を実行し、`parse_help` (Rust 側に移植) の結果を `Vec<OptionEntry>` として返す。フロントエンドは invoke で取得。Rust 側に `parse_help` を `src/core/` または `src/ui/` に移植する (現状は git 履歴にのみ存在)。

- 代替案: Svelte 側で --help をパース → Rust の process 実行が面倒。Rust 側で統一する方が一貫性が高い。

### D2: テンプレートの保存先と形式

`Workspace.app_root/templates.txt` (1 行 1 テンプレート)。`#` で始まる行と空行はスキップ。`load_templates` command が `Vec<String>` を返す。

### D3: UI コンポーネント

shadcn-svelte の `Dialog` (ポップアップ), `ScrollArea`, `Button`, `Textarea` (または Input) を使用。Tailwind 4 でスタイリング。

### D4: ナビゲーション

Options ページは単一の Svelte コンポーネント。←/→ ボタンで画面遷移を親 (App.svelte) に通知 (callback)。bootstrap 未完了時は disabled。

### D5: オプション挿入の UX

一覧で項目をクリック → コマンド textarea に `--long <METAVAR>` を追記。プレースホルダ `<METAVAR>` を選択状態にする (Svelte の textarea selection API)。

## Risks / Trade-offs

- [parse_help の移植] → git 履歴から `src/ui/tui/options.rs` を復元し、ratatui 部分を除去して `src/core/` に配置する必要がある。Phase 1 では Rust 側に移植、Svelte 側は invoke で取得。
- [shadcn Dialog の使い方] → shadcn-svelte の Dialog コンポーネントの API を確認する必要がある。 unfamiliar なら `div` + overlay で自作。
- [textarea の選択状態] → Svelte 5 では `bind:this` + `setSelectionRange` で制御。実装コストあり。

## Open Questions

なし (スコープ・技術スタックは探索で確定済み)。