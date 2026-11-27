# Proposal

## Why

`test-bootstrap-outcome-matrix` で 6561 通りの状態遷移を網羅したが、精査すると「オーケストレータが実際に一時成果物を消すか」「watch が Running → 確定の順で1回だけ公開するか」「UI が finished で終わるか」は一度も検証されていなかった。オラクルも狭い24ケースしか独立検証しておらず、テストが通っても抜け穴が残る状態である。

## What Changes

- `ScriptedRunner` から一時 ZIP / yt-dlp / 展開ディレクトリを `BootstrapContext` へ注入できるようにし、成功・失敗の両終了パスで3種類すべてが消えることを `orchestrate_with` 経由で検証する
- 既存の cleanup テストを3種類すべてへ拡張する
- 複数スキップ・失敗後スキップ・全スキップなど混合パターンの手書き期待値を追加し、オラクル自体を独立検証する
- `ui::run` のパネル側ループを書き込み先差し替えでテスト可能にし、`finished` での終了を検証する。非 TTY 側だけを通っている誤名テストを正しい名前に直す
- watch の公開列を購読して `Running` → 確定の順序と確定が1回だけであることを検証する
- `ScriptedRunner` がバージョン値を注入できるようにし、失敗時 Result にバージョン行が残ることを検証する
- テスト内に I/O がないという記述を「網羅ループ内に I/O がない」へ修正し、artifact と実装を整合させる
- `orchestrate_with` の戻り値と公開された Result 行の一致、段階 ID と順序、helper の不正入力耐性を検証し、重複した Done 行を混合ケースへ置き換える

## Capabilities

### New Capabilities

なし

### Modified Capabilities

- `runtime-bootstrap`: `bootstrap の fail-fast` に、3種類の一時成果物が成功・失敗のどちらの終了パスでも削除される受入シナリオを追加する
- `cli-progress-display`: `取得中の継続的な更新` に Running→確定の公開順、`終了時の端末復元` に finished での UI 終了、`状態と結果の表示` に Result のバージョン行保持の受入シナリオを追加する

## Impact

- `src/bootstrap.rs`: `ScriptedRunner` の拡張、cleanup / 遷移列 / Result 行 / 段階 ID の検証追加、helper の強化
- `src/ui.rs`: パネル側ループのテスト可能性と `finished` 終了のテスト追加、テスト名修正
- `openspec/specs/runtime-bootstrap/spec.md` と `openspec/specs/cli-progress-display/spec.md`: 受入シナリオ追加（sync 時）
- 本番の bootstrap / UI 挙動、CLI 表示、state 形式、依存クレートは変更しない
