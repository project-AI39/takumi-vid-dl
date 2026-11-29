# Tasks

前提: `tui-screen-skeleton` が archive 済みで、spec 6件 / unit 144件を基準とする。bootstrap の段階集合・終了コード・`RESULT` 以降の画面は変更しない。

## 1. 精細なアートとアニメーション進捗

- [x] 1.1 「匠」/`VIDEO`/`DOWNLOADER` の3つのブロックアート定数と、画面横座標から色を決める純粋関数を追加する。verify: unit test が pass すること
- [x] 1.2 `render_frame()` の中央パネルと二重線枠を廃し、`RESULT` 以降を含む全画面を背景色だけの描画領域にする。verify: `TestBackend` で四隅まで背景が描画され、枠文字が残らないこと
- [x] 1.3 3つのアートを描画領域へリサンプリングして拡大／縮小し、端末サイズに合わせた最大サイズで表示する。verify: 大きい端末ほどブロック数が増えること
- [x] 1.4 ロゴ画面から操作ボタン、進捗バー、段階名、スピナー、タグライン、画面見出しを削除し、ブロックアートだけを表示する。verify: ロゴ画面にそれらの文字列が残らないこと
- [x] 1.5 3つのアートをフォント由来の高解像度ビットマップから、端末セル数の2倍のピクセルキャンバスへ4分割ブロックで描画する。verify: フォント由来の「匠」グリフが4分割ブロックで表示され、端末サイズ変更に追従する unit test が pass すること
- [x] 1.6 発色を左端から右端へ変更し、未到達タイルは白、到達タイルは鮮やかなグラデーション色にする。境界のグローと到達済みのパルスを維持し、`flow` が右端へ到達してから `RESULT` へ遷移するようにする。verify: flow=0 が全面白、途中で左が色付き右が白、境界が最も明るい、tick でパルスが変わり、flow が1に達するまで遷移しない unit test が pass すること
- [x] 1.7 既存のロゴ関連 unit test を新しい表現へ更新する。verify: 数値パーセントとバイト数が表示されない既存 test が引き続き pass し、unit 153件以上がすべて pass すること

## 2. ゲートと実機確認

- [x] 2.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 153件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 153 / validate 7件、4分割ブロック版で再確認）
- [x] 2.2 実端末で精細なアートと左→右のアニメーション進捗を確認し、結果を task 行へ追記する。verify: 未到達が白で到達済みが色付き、右端まで到達してから遷移すること。ユーザー確認による — PASS（4分割ブロックの字形、白→色の流れ、右端到達後の遷移を確認）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
