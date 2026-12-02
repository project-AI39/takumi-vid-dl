# Proposal

## Why

Tauri foundation (`tauri-gui-foundation`) が完了し、空ウィンドウ + bootstrap コマンドが動作する状態になった。次のステップとして、最も情報量が多い「オプション指定画面」を Svelte ページとして実装する。CLI に不慣れなユーザーが GUI で yt-dlp コマンドを組み立てられるようにする。

## What Changes

- `frontend/src/routes/Options.svelte` (または `App.svelte` の Options ビュー) を新設する。
- Svelte コンポーネント: ベースコマンドエリア (textarea + ☰/⧉/←/→ ボタン) + 2 つのポップアップ (yt-dlp オプション一覧 / テンプレート一覧)。
- Tauri command `fetch_ytdlp_help` を追加し、`parse_help` の結果をフロントエンドに返す。
- テンプレートは `app_root/templates.txt` (1 行 1 テンプレート) から読み込む。Tauri command `load_templates` を追加。
- オプション挿入 (フラグ + プレースホルダ選択) とフォーカス管理を Svelte 側で実装。
- `gui-wizard` capability に Options ページの requirement を追加する。

## Capabilities

### New Capabilities

- `gui-wizard`: Tauri 2 ベースの対話 GUI。本 change では Options ページ (コマンドビルダー + yt-dlp オプション一覧 + テンプレート一覧ポップアップ) の挙動を規定する。`tauri-gui-foundation` で scaffold 済みの capability を継続。

### Modified Capabilities

なし (CLI 契約は不変)。

## Impact

- Affected code: `frontend/src/` (新規 Svelte コンポーネント), `src-tauri/src/lib.rs` (fetch_ytdlp_help / load_templates commands), `src/ui/gui/` (既に除去済み、参照しない)。
- Dependencies: 既存 (Svelte 5, shadcn-svelte, Tauri 2)。新規依存なし。
- Unchanged: Rust コア (core/startup/video/infra), CLI ルート, Tauri foundation (bootstrap/run_ytdlp commands)。