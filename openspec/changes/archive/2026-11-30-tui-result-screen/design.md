# Design

## Context

動機と範囲は `proposal.md` を参照。確定した事実は次のとおり。

- `src/ui/tui.rs` の `screen_lines()` が `Screen::Result` を「（仮画面）」と `state.error` だけとして生成している
- `ProgressState` は8段階の状態、`ResultData`（各行と経過時間）、`error`、`finished` を保持する
- `ResultRow::display_value()` は FFmpeg 系の ` Copyright` 以降を除く既存ロジックを提供する
- `src/ui/render.rs` のコンパクトパネル用ヘルパーは private で、既存ルート（引数あり／非 TTY）が使用している
- フル画面 UI は枠なし・全画面・外周2セル余白・下端ボタンという意匠が確立している

## Goals / Non-Goals

**Goals:**

- bootstrap の結果を一画面で読み取れるようにする
- 8段階と6つの Runtime 値を欠けずに表示する
- 成功・失敗を色と見出しで即座に判別できるようにする
- 既存の画面意匠と操作契約を維持する

**Non-Goals:**

- 既存のコンパクトパネル（`render.rs`）の変更
- `startup` / `core::progress` / `video` のロジック変更
- ダウンロード結果の表示
- 新しい外部依存の追加

## Decisions

### 1. 結果画面は専用モジュールで描画する

`src/ui/tui/result.rs` を追加し、`render_result(frame, area, state, tick)` を純粋関数として実装する。既存の `screen_lines()` から `Screen::Result` を外す。

- 代替案: `render.rs` の private ヘルパーを public にして流用する → 既存ルートとフル画面 UI が結合し、片方の変更が他方へ伝播する。却下
- `ResultRow::display_value()` と `panel_label()` は public なので流用する

### 2. レイアウトは上部見出し＋左右2列＋下部サマリにする

`frame.area()` から2セルの余白を取り、`Layout::vertical` で見出し / 本体 / サマリ / ボタン領域へ分ける。本体は `Layout::horizontal` で左に8段階、右に6つの Runtime 値を置く。端末幅が80列未満の場合は縦積みに切り替える。

- 利点: 横長の端末で空き領域を減らし、段階と値を同時に比較できる
- 見出しはロゴと同じ4分割ブロックのピクセルアート `READY` / `FAILED` とし、成功緑・失敗赤のグラデーションで描く（利用者の選択でグラフィック重視に変更）
- 段階には連番、状態マーク、バッジ、区切り線を付け、下部には4つの統計ブロックを置いて空き領域を装飾に使う。Runtime のパスとバージョンは折り返して全文表示する

### 3. 状態の表現は既存の記号系を踏襲する

成功 `✓`、スキップ `↷`、失敗 `✗`、未実行 `–` と、`done` / `skip` / `error` / `halt` のバッジを使う。失敗時は段階名の後ろに理由を付ける。色は成功緑、スキップ灰、失敗赤、ラベル灰、値マゼンタという既存の配色を維持する。

### 4. ボタンと余白は共通の仕組みを使う

下端の操作ボタンは `tui.rs` の `footer_buttons()` を再利用する。キー／マウスの正規化と `navigate()` は既存のまま変更しない。外周2セルの余白も既存の `inset()` を使う。

### 5. テストは TestBackend で行う

`TestBackend` に結果画面を描画し、8段階・6ラベル・READY/FAILED・経過時間・エラー理由・ボタン・ダウンロード情報の不在を検証する。実端末での最終確認はユーザーが行う。

## Risks / Trade-offs

- [狭い端末で2列が潰れる] → 幅80列未満では縦積みに切り替え、ラベルと値の折り返しを許容する
- [長いパスやバージョン文字列がはみ出す] → `fit_value()` と同じ方針で末尾を省略し、パスの場合は末尾を残す
- [失敗時に未実行段階が増える] → `Aborted` を `–` / `halt` として表示し、完了数には算入しない
- [既存の compact panel と配色が微妙にずれる] → 既存の色定数を再利用し、フル画面側だけ明度を上げる

## Migration Plan

1. S1: `result.rs` とテストを追加し、`screen_lines()` から Result を外す
2. S2: 見出し・段階・Runtime・サマリ・ボタンを接続する
3. S3: 狭い端末向けの縦積みを追加する
4. S4: `TestBackend` と実端末で確認し、spec を sync / archive する

ロールバックはこの change の commit を revert する。既存ルートと bootstrap ロジックは変更しないため、影響は結果画面に限定される。

## Open Questions

なし。
