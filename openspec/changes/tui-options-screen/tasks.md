# Tasks

前提: `tui-caustics-background` が archive 済みで、spec 6件 / unit 168件を基準とする。pass-through 契約、bootstrap / download ロジック、既存 compact panel は変更しない。

## 1. オプション画面の実装

- [x] 1.1 `src/ui/tui/options.rs` に `OptionEntry`（セクション、短い／長いオプション、メタ変数、説明）と `parse_help()` を追加する。verify: 固定サンプルでセクション・オプション・メタ変数・説明継続がパースされる unit test が pass すること
- [x] 1.2 yt-dlp 実行ファイルパスを `app::run_tui()` から TUI へ渡し、`--help` を `spawn_blocking` で取得する。verify: 取得失敗時も空一覧で描画が続く unit test が pass すること
- [x] 1.3 左に10行の一覧とスクロールバー、右に選択中オプションの説明を描画する。verify: `TestBackend` で10行とスクロールバー・選択行の強調・説明が表示される unit test が pass すること
- [x] 1.4 下部に実行コマンドのプレビューと編集可能な入力欄を描画する。verify: 両領域が表示され、プレビューが入力欄のトークンから生成される unit test が pass すること
- [x] 1.5 `Focus::{List, Input}` を追加し、Tab とマウスクリックでフォーカスを切り替える。verify: Tab とクリックでフォーカス状態が変わる unit test が pass すること
- [x] 1.6 一覧フォーカスで ↑↓ / j k による選択移動とスクロール、Enter による挿入、Esc による前画面遷移を実装する。verify: 選択とスクロールが変化し、境界で止まる unit test が pass すること
- [x] 1.7 メタ変数付きオプションを `[--format <FORMAT>]` として挿入し、プレースホルダを選択状態にする。値なしオプションはフラグだけを追加する。verify: 挿入後すぐの文字入力がプレースホルダを置換する unit test が pass すること
- [x] 1.8 入力欄で文字 / Backspace / ←→ の編集、Enter でのトークン確定、Esc で一覧へ戻る動作を実装する。q は一覧フォーカス時のみ終了し、Ctrl-C は常に終了する。verify: 各キー操作と q / Ctrl-C の挙動を検証する unit test が pass すること
- [x] 1.9 一覧行と入力欄のクリック領域をキャンバス座標で判定する。verify: キャンバス内のクリックで正しくフォーカスと選択が変わる unit test が pass すること
- [x] 1.10 `render_frame()` に Options 画面を接続し、キャンバス寸法をこの画面の必要サイズへ更新する。verify: どの画面でも同じキャンバス寸法が使われ、既存 unit 168件がすべて pass すること

- [x] 1.11 入力待機を単一のブロッキングタスクと mpsc チャネルへ集約し、ループごとの spawn_blocking によるイベント取りこぼしを解消する。verify: 連続キー入力とボタンクリックがすべて処理されることを実端末で確認すること

- [x] 1.12 キーのリピートイベントを1フレームにつき最新1件だけ処理し、手を離した後にスクロールが続かないようにする。verify: 長押し後すぐに移動が止まることを実端末で確認すること

- [x] 1.13 一覧・説明・コマンド・入力の各エリアを白い二重線で囲み、左右ペインの境界をキャンバスの中央へ配置する。スクロールバーを本体エリアの全高へ合わせる。verify: `TestBackend` で4つの二重線枠と中央の境界、全高のスクロールバーが描画される unit test が pass すること

- [x] 1.14 キャンバス外周に白い二重線を一周させ、内側の各要素を単線に変更する。アクティブ要素だけ枠線色を変え、クリックと Tab で切り替える。verify: `TestBackend` で外周二重線とアクティブ枠色が変化する unit test が pass すること
- [x] 1.15 入力欄を廃止し、コマンド欄を折り返し付き5行の直接編集領域に統合する。一覧で選択した項目は自動追加する。verify: 折り返し表示とクリック位置へのカーソル移動を検証する unit test が pass すること
- [x] 1.16 説明にもスクロールバーを追加し、一覧と説明のスクロールバーをドラッグ／クリックで操作する。verify: スクロール位置が変化する unit test が pass すること
- [x] 1.17 下部ボタンを `Back`（左端）と `Next`（右端）の英語2つに変更し、Quit ボタンを削除する。verify: `TestBackend` で2ボタンと位置が確認できる unit test が pass すること

- [x] 1.18 イベント間引きでクリックの Down が Up に上書きされる問題を修正し、一覧・説明・コマンドの枠線を含む全域を1クリックでアクティブ化する。verify: Down+Up が連続しても Down が処理され、各領域の枠線クリックでフォーカスが変わる unit test が pass すること

- [x] 1.19 マウス制御を全て廃止し、Tab とキーのみでアクティブ要素を切り替える。ボタンはキーで選択・実行し、クリック判定コードを削除する。verify: マウスイベントに依存せず3要素とボタンを操作できる unit test が pass すること

- [x] 1.20 Tab を一覧・説明・コマンドの3要素だけに限定し、Bottom 行に利用可能なキー（esc / enter / Tab / space / ↑ / ↓ / → / ←）をフォーカス別に表示する。verify: Tab が3要素で循環し、キー説明行が変化する unit test が pass すること
- [x] 1.21 一覧で Space を押すと選択項目がコマンド末尾へ追加される。verify: Space 挿入と Enter で次画面へ進む unit test が pass すること
- [x] 1.22 コマンド欄の現在位置を点滅表示し、文字／Backspace／左右キーで編集できるようにする。verify: 点滅フレームと編集結果を検証する unit test が pass すること

## 2. ゲートと実機確認

- [x] 2.1 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 168件以上 pass / `openspec validate --all --strict` pass であること — PASS（fmt 0 / warning 0 / unit 182 / validate 7件（キー操作再設計後））
- [x] 2.2 実端末でオプション画面を確認し、結果を task 行へ追記する。verify: 250項目の一覧が10行でスクロールでき、説明・コマンド・入力が表示され、Tab／クリック／挿入が動作すること。ユーザー確認による — PASS（入力取りこぼしと長押し残りを修正後、すべて動作）

## Workflow follow-up

- 全タスク完了後に verify → sync → archive → commit を行う
- キャンバス寸法の確定後、出力ディレクトリ／URLs／実行画面を別 change で実装する
