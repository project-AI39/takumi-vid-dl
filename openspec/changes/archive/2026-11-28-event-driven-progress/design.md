# Design

## Context

動機は `proposal.md` を参照。前提は `refactor-domain-layout` の S2.5 が PASS 済みであること。S3.5 以降の出力比較は、その時点の S2.5 出力を基準に行う。現状の進捗は `watch<ProgressState>` を各段階が `send_modify` で直接書き換える構成で、tokio 1.54 に version API が無いため「`Running` → 確定が1回だけ」を厳密に観測できない。テストは `expected_from_script` と `expected_from_codes` が production の fail-fast ルールを二重に再実装し、手書き24件がその2つを突き合わせている。Result は `Vec<String>` で、UI が `": "` 分割・ラベル置換・`" Copyright"` 検索を行う。

## Goals / Non-Goals

**Goals:**

- 状態への書き込みを `emit(event) → apply(event)` の単一経路にする
- 厳密な公開順をイベント列として直接検証できるようにする
- Result を構造化し、ラベルの意味を一箇所へ集約する
- 24件と6561件が同じ法則で検証されるようにする
- 外部から見える出力・表示・終了タイミングを一切変えない

**Non-Goals:**

- 複数フェーズの導入と `run_phase` 汎化（後続 change）
- `watch` の廃止と UI 側での fold（後述の判断で採用しない）
- ダウンロード処理
- spec の変更（挙動が不変のため）

## Decisions

### 1. `ProgressEvent` を真実とし、`apply(event)` が唯一の書き込み口になる

各段階は状態を直接書かずイベントを発行する。`watch::Sender<ProgressState>` は `EventSink` の実装として `send_modify(|s| s.apply(event))` を行うだけ。イベント型は最初からフェーズ対応の形で定義し、後続 change で型を作り直さなくて済むようにする。

```
ProgressEvent
  PhaseStarted  { phase: Phase }
  StepStarted   { phase: Phase, step: ... }
  StepCompleted { phase: Phase, step: ..., completion: Completion }
  ResultRow     { key: ResultKey, value: String }
  PhaseCompleted{ phase: Phase, elapsed: Duration }
  Failed        { phase: Phase, message: String }
  Finished      { elapsed: Duration }
```

`Phase` は値レベルの列挙（`Bootstrap` / `Download`）とし、S4 では `Bootstrap` だけが使われる。`Download` バリアントを足すだけで後続 change の `run_phase` に対応できる。

代替案: 直接 `send_modify` を残し、テスト側に recorder を足す。却下。recorder が記録する値は結局イベント列と同じで、公開順の検証のために同上の型を後から導入することになるため。

### 2. `watch` による状態投影は維持し、イベントのみの構成は採らない

producer はイベントと状態の両方を持つが、状態はイベントから `apply` で導かれた読み取り専用の投影であり、独立した更新経路は存在しない。

代替案 A: `watch` を廃し view がイベントを fold する。却下。最終状態を検証するには fold が production と test のどちらかに必要で、検証独立性はイベント列の法則で既に得られるため、fold の置き換えだけでは利点がなく UI テストと契約の書き換えコストが増える。
代替案 B: Reporter trait（メソッド呼び出し）。却下。呼び出し順を検証する mock を作った時点でイベント列へ回帰するため。
代替案 C: Typestate 状態機械。却下。全 3^8 の失敗注入をループで表現できないため。

### 3. Result は `ResultKey` / `ResultRow` 構造化し、取得時に発行する

`Vec<String>` を廃し、UI は `": "` 分割もラベル置換も行わない。取得時に ResultRow イベントを発行するため、失敗時に取得済み行が残る性質は特別処理ではなく構造的な結果になる。`ResultKey` が `cli_label` と `panel_label` を提供し、既存の出力文字列を維持する。

代替案: `Vec<String>` のまま整形ヘルパーを足す。却下。ラベルの意味が producer と UI に分散したままになるため。

### 4. UI の終了条件は状態ストリーム閉鎖へ変更する

`finished` は「最終表示のスタイル」だけを表す値として残し、状態には引き続き含まれる。描画ループはチャネルが閉じた時点で、最新状態が `finished` を示していれば最終描画をして終了する。panel / plain の両ループで同じ条件を使う。

代替案: `finished` による終了を維持。却下。将来の複数フェーズで最初のフェーズの完了時に UI が終了してしまうため。

spec を変更しない根拠: 既存 spec の「完了状態で UI 終了」は、ストリーム閉鎖時に最新状態が既に完了を示しているという形で満たされ、外部から観測できる終了タイミングと表示は変わらない。したがって `skip_specs: true` を維持する。

### 5. テストは単一入力と単一の法則集合へ集約する

入力は `[ScriptOutcome; 8]` のみ。`assert_laws` が「桁 → 期待イベント列」から期待値を計算し、実行範囲・確定値・abort・完了・部分 Result・cleanup を検証する。`Expected` / `expected_from_script` / `expected_from_codes` / 手書き期待値カラムは削除する。手書き24件は「名前 + スクリプト」だけを残す。

生の `ProgressEvent` は比較しない。`PhaseCompleted.elapsed` と `Finished.elapsed` は実行ごとに変わり、`ResultRow.value` には一時パスやネットワーク依存のバージョン値が入るため、期待値を事前に計算できない。`Event::shape()` がこれらを落とした `EventShape` を返し、`expected_shapes(script)` と比較する。`elapsed` は非負であることだけを別法則で検証し、`ResultRow` は key の並びと取得済み key の存在だけを期待値に置く。value の文字列一致は Gate S3.5 の出力比較で担保する。

代替案: 既存オラクルを維持し、イベント法則を併存だけさせる。却下。状態機械の二重実装が残り、古いオラクルを消す作業が先送りになるため。ただし移行中は S4 で併存させる（後述）。`rejects_malformed_expected_codes` の廃止に伴い、unit は 75 → 74 になる。S5.5 以降の基準は 74 / integration 2 とする。

### 6. 段階導入 S4 で、まずイベントを併走させ、S5 で書き込み口を統一する

S4 では `emit` と既存 `send_modify` を並行させ、古い `assert_state` と新しい `assert_laws` を両方 pass させる。S5 で直接 `send_modify` を消し、`emit → apply` に統一する。これにより厳密検証が先に手に入り、書き込み口の変更は小さな差分で済む。

`orchestrate_with` の署名は S4 で `&impl EventSink` を受け取る形へ拡張する。本番は `watch::Sender<ProgressState>` へ `apply` を委譲する sink を、テストは「イベントを記録しつつ `watch` へも apply する」composite sink を渡す。同じ実行から旧 `assert_state`（最終状態）と新 `assert_laws`（記録したイベント列）の両方が検証できる。

非 TTY 出力では、view は `ResultRow` を内部へバッファし、ストリーム閉鎖時にまとめて出力する。イベント到着ごとに print しない。現在の `run_plain` が完了時に Result 行を出す順序を維持するためである。

## Risks / Trade-offs

- [イベント経由の更新で再描画回数が変わる] → `PanelWriter` は同一内容をスキップするため見た目は不変。Gate S3.5 / S5.5 で実 TTY を確認
- [Result の出力文字列が変わる] → `ResultKey::cli_label` で既存文字列を固定。Gate S3.5 では S2.5 出力と platform / runtime directory 行を完全一致比較する。バージョン行は日次チェックとネットワークに依存するため比較対象外
- [イベントが二重発行されて法則が通らない] → ゲートに変異確認（一時的に二重 emit して fail を見る）を含める
- [テスト書き換えが大きい] → `Expected` と二重オラクルを消す分、正味は減る。S4 では併存させるため一時的に増える
- [UI 終了条件の変更で表示が壊れる] → S5.5 を唯一の表示変更ゲートとし、ユーザー承認を必須にする

## Migration Plan

1. `S3` Result 構造化 → `S3.5` 出力一致ゲート
2. `S4` イベントと法則テストの併走追加 → `S4.5` 厳密検証ゲート（変異確認を含む）
3. `S5` 書き込み口を `emit → apply` に統一、UI 終了を閉鎖へ → `S5.5` 表示ゲート

各 step は1 commit。ゲート失敗時はその commit を revert する。具体的な確認内容は `tasks.md` を参照。
