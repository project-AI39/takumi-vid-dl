# Tasks

前提: `tui-result-screen` が archive 済みで、spec 6件 / unit 162件を基準とする。bootstrap / download ロジック、既存 compact panel、各画面のコンテンツは変更しない。

## 1. 背景アートとキャンバス

- [x] 1.1 `src/ui/tui/background.rs` を追加し、正規化座標と漂う特徴点から `d2 - d1` によるコースティクス強度を求める純粋関数を実装する。verify: 異なる端末サイズで同じ正規化座標の強度が一致する unit test が pass すること
- [x] 1.2 ハーフブロック `▀` の前景色／背景色に上下2ピクセルの濃淡を割り当て、深海シアンの暗い階調で端末全域へ描画する。verify: `TestBackend` で背景セルが半ブロック文字とシアン系の色を持つ unit test が pass すること
- [x] 1.3 背景アニメーションを約10秒周期・50ms更新（位相STEP 0.05）で駆動する。verify: 同じ状態で tick が進むと網目の位相が小幅に変化し、周期で戻る unit test が pass すること
- [x] 1.4 `render_frame()` を「背景 → キャンバス」の順に描画し、全画面で共通の暫定キャンバス矩形を中央配置する。verify: `TestBackend` でキャンバス外に背景が残り、どの画面でも矩形が同じ unit test が pass すること
- [x] 1.5 キャンバス境界にグローや影を描かず、背景とフラットに接続する。verify: キャンバス外周の背景が内側に向かって明るくならず、通常のコースティクスと同じ明るさになる unit test が pass すること
- [x] 1.6 マウス座標をキャンバス座標へ変換し、`footer_buttons()` とボタン判定をキャンバス基準にする。verify: キャンバス内のボタンをクリックしたときだけ対応する `Nav` が返る unit test が pass すること
- [x] 1.7 ロゴ画面と結果画面をキャンバス内へ収め、既存 unit 162件を維持する。verify: `TestBackend` で両画面がキャンバス内に収まり、全テストが pass すること

## 2. ゲートと実機確認

- [x] 2.3 コースティクスの特徴点をフレームごとに事前計算し、セルごとの三角関数呼び出しを削減する。verify: 200x60 で1フレームの描画時間が50ms 予算に対して十分な余裕を持つことと、既存 unit がすべて pass すること

- [x] 2.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 162件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 168 / validate 7件（最適化後））
- [x] 2.2 実端末で背景とキャンバスを確認し、結果を task 行へ追記する。verify: 端末サイズを変えても構図が保たれ、キャンバス外に背景が見え、境界に装飾がないこと。ユーザー確認による — PASS（グロー廃止、50ms更新の滑らかな動きを確認）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
- キャンバス寸法の最終確定はオプションブラウザ実装後の別 change で行う
