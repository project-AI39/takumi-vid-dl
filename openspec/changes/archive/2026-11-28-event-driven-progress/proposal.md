# Proposal

前提: `refactor-domain-layout` の S2.5 が PASS 済みであること。出力比較の基準はその時点の結果を使う。

## Why

進捗状態が `watch` の直接書き換えで管理されているため、「`Running` → 確定が1回だけ」という公開順を厳密に検証できない（tokio 1.54 には version API が無い）。さらにテストのオラクルが production の状態機械を3重に複製しており、同じ誤りを共有しても検証が通ってしまう。進捗をイベント列として扱い、検証を独立させる必要がある。

## What Changes

- `ProgressEvent` と `EventSink` を導入し、状態への書き込みを `apply(event)` の単一経路に統一する
- `Result` を `ResultRow` / `ResultKey` に構造化し、UI の文字列パース（`": "` 分割・`pretty_label`・`" Copyright"` 検索）を削除する
- 取得済みの結果行は発行時にイベントとして届くようにし、失敗時の部分 Result を特別処理ではなく構造的な性質にする
- UI の終了条件を「完了フラグ」から「状態ストリーム閉鎖」へ変更し、panel / plain の描画ループを同じ終了条件へ揃える
- テストを単一入力 `[ScriptOutcome; 8]` と単一の法則集合 `assert_laws` へ集約し、`Expected` と二重のオラクルを廃止する
- 手書き24件と全6561件が同じ法則を通すようにする

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。出力・表示・終了条件はすべて不変の純粋リファクタのため `.openspec.yaml` で `skip_specs: true` を設定する。公開順の厳密な検証はテストの性質の変更であり、システムの振る舞いの変更ではない）

## Impact

- 変更: `src/progress.rs`、`src/ui.rs`、`src/bootstrap.rs`、`src/bootstrap/tests.rs`
- spec: 変更なし（`skip_specs: true`。挙動が不変のため）
- 表示文字列と非 TTY 出力は不変。厳密な公開順の検証が新たに可能になる
