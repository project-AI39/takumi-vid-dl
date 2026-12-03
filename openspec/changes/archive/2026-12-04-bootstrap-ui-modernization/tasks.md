# Tasks

## 1. shadcn-svelte コンポーネントの追加

- [x] 1.1 `frontend/` で `npx shadcn-svelte@latest add card progress badge separator scroll-area` を実行し、`src/lib/components/ui/{card,progress,badge,separator,scroll-area}/` が生成されることを確認する
- [x] 1.2 生成されたコンポーネントの import パスが `$lib/components/ui/...` で解決でき、`npm --prefix frontend run build` が exit 0 であることを確認する

## 2. Bootstrap.svelte の書き換え

- [x] 2.1 既存のイベント処理・状態管理を維持したまま、レイアウトをカード型ステッパーに置き換える（ヘッダー + プログレスカード + ステップタイムラインカード + ランタイム情報カード + 完了ステータス）し、`npm --prefix frontend run build` が exit 0 であることを確認する
- [x] 2.2 各ステージ行に Lucide アイコン（pending: Circle / running: Loader2 spin / success: Check / skipped: Minus / failed: X / aborted: Minus）と Badge でステータスを表示し、`npm --prefix frontend run svelte-check --tsconfig ./tsconfig.app.json` が警告 0 であることを確認する
- [x] 2.3 プログレスバー（完了数/8）と完了時の大きなチェック + フェードイン演出（`transition:fade`）を実装し、`npm --prefix frontend run build` が exit 0 であることを確認する

## 3. テーマ調整

- [x] 3.1 `app.css` の `:root` および dark メディアクエリの `--primary` をインディゴ系に変更し、`npm --prefix frontend run build` が exit 0 であることを確認する

## 4. 検証

- [x] 4.1 `npm --prefix frontend run build` と `npx --prefix frontend svelte-check --tsconfig ./tsconfig.app.json` がともに exit 0 であることを確認する
- [x] 4.2 `npm run tauri:dev` の smoke（ウィンドウ表示 + bootstrap 進行 + 自動遷移）が通ることを確認する

## 5. UI polish（余白活用 + モダン化）

- [x] 5.1 グラデーション背景 + グラスモーフィズム + 2カラム grid + グラデーションテキスト/プログレス + hover scale + staggered animation + confetti + ヘッダーバンドを実装し、`npm --prefix frontend run build` が exit 0 であることを確認する
- [x] 5.2 `npm run tauri:dev` の smoke（ウィンドウ表示 + bootstrap 進行 + confetti 発火 + 自動遷移）が通ることを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.
" path">
D:\mycode\takumi-vid-dl\openspec\changes\bootstrap-ui-modernization\tasks.md