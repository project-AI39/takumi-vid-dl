# Design

## Context

See `proposal.md` - Why. Options ページの次画面として、出力フォルダ + URL + コマンドプレビューを 1 画面にまとめる。フォルダ選択には Tauri 2 の dialog plugin を使用する。

## Goals / Non-Goals

**Goals:**
- `Run.svelte` コンポーネントを作成し、3 セクション (出力フォルダ / URL 入力 / コマンドプレビュー) を表示する。
- `select_folder` Tauri command でフォルダダイアログを開き、選択結果を入力欄に反映する。
- `App.svelte` で画面遷移 (Options → Run) を管理する。

**Non-Goals:**
- 実際のダウンロード実行 (Run ボタン) は後続 change。
- フォルダダイアログのカスタマイズ (フィルタ等) は後続。

## Decisions

### D1: フォルダダイアログ

`tauri-plugin-dialog` を使用。`app.dialog().file().blocking_pick_folder()` でフォルダを選択。選択結果を `String` で返す。plugin は `src-tauri/Cargo.toml` に追加し、`lib.rs` の setup で登録する。

- 代替案: HTML `<input type="file" webkitdirectory>` → Tauri のネイティブダイアログの方が UX が良い。

### D2: 画面遷移

`App.svelte` で `screen` state (`'options' | 'run'`) を管理。Options の → ボタンで `screen = 'run'` に切り替え。Run の ← ボタンで `screen = 'options'` に戻る。

### D3: コマンドプレビュー

Options ページのコマンド + `--output-dir <folder>` + URL を結合して表示。リアルタイムで更新 (Svelte reactivity)。

## Risks / Trade-offs

- [tauri-plugin-dialog の API] → Tauri 2 の dialog plugin は `app.dialog()` でアクセス。blocking_pick_folder は sync だが、command は async なので `spawn_blocking` で実行。
- [フォルダパスの OS 差異] → Tauri が OS ネイティブのパスを返す。そのまま表示。

## Open Questions

なし。