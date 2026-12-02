# Tasks

## 1. レイアウト再構成

- [x] 1.1 Options.svelte の overlay を単一 overlay + 2 パネル構成に変更し、☰/⧉ ボタンで表示パネルを切り替える (npm run build)
- [x] 1.2 プリセット一覧パネルに title + 複数行 desc + 確定ボタンを表示する (npm run build)
- [x] 1.3 オーバーレイ背景クリックでポップアップを閉じる (手動: browse で確認)

## 2. 仮想スクロール

- [x] 2.1 テンプレート一覧を仮想スクロール (1000 件、viewport ±2 バッファ、固定高さ 54px) に変更する (npm run build)
- [ ] 2.2 スクロール時の描画件数が一定 (≈ viewHeight/54 + 4) であることを確認する (手動 / devtools: 未検証)

## 3. 検証

- [x] 3.1 `npm run build` (frontend) が exit 0 で完了することを確認する
- [x] 3.2 `cargo tauri dev` で Options ページが表示され、ポップアップが動作することを確認する (手動: browse で確認)
- [x] 3.3 `openspec validate --all --strict` が pass することを確認する

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- Verify the archived result with `openspec validate --all --strict`.