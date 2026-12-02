# Tasks

## 1. Bootstrap 配線

- [x] 1.1 Bootstrap.svelte に `invoke('bootstrap')` を追加し、bootstrap が実行されることを確認する (npm run build)
- [x] 1.2 `invoke` の resolve 後に Options 画面へ遷移することを確認する (手動: cargo tauri dev)

## 2. Run 配線

- [x] 2.1 Run.svelte の ▶ Run ボタンで `invoke('run_ytdlp', { argv })` を呼び出す (npm run build)
- [x] 2.2 invoke resolve 後に Execution 画面に遷移することを確認する (手動)

## 3. Execution 配線

- [x] 3.1 Execution.svelte で invoke resolve 後に `showBackToTop = true` を設定する (npm run build)
- [x] 3.2 `log` event を listen してログ行をリアルタイムで追記することを確認する (手動)

## 4. Rust 側配線

- [x] 4.1 `ResultRow` に `display_key` フィールドを追加し、`ResultKey::label()` の値を設定する (cargo build)
- [x] 4.2 フロントエンドで `row.display_key` を表示するように更新する (npm run build)

## 5. エラーハンドリング

- [x] 5.1 Options.svelte の `listen` を try/catch で囲む (npm run build)
- [x] 5.2 不要な `bootstrap-done` リスナーを削除し、`bootstrapDone` の初期値を `true` にする (npm run build)
- [x] 5.3 a11y 警告を解消する (overlay div に role/tabindex) (npm run build)

## 6. 検証

- [x] 6.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 6.2 `cargo tauri dev` で Bootstrap → Options → Run → Execution の全フローが動作することを確認する (手動)
- [x] 6.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
