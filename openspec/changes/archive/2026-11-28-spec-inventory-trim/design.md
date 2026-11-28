# Design

## Context

動機は `proposal.md - Why` を参照。現行リポジトリの `openspec/specs/` には7 capability があるが、そのうち `runtime-staging` / `runtime-packaging` / `release-publishing` は2026-11-27の1回限りリリース作業の手順だった。対応する `scripts/` 2本は commit `6130217` で削除され、現在は `archive/` に旧 Tauri プロジェクトと change artifacts が残るだけである。残る4 spec は現行 Rust CLI の挙動を表している。

## Goals / Non-Goals

**Goals:**

- 実装が存在しない1回限りの capability を main spec セットから外す
- 削除される要件の履歴を archive の change artifacts に残す
- 削除後も `openspec validate --all --strict` が通る状態にする

**Non-Goals:**

- アプリ本体・CI・ダウンロード実装の変更
- archive 済み change artifacts の書き換え
- 将来的にリリース作業を再自動化すること（その場合は新しい change で定義する）

## Decisions

### 1. capability 単位で全 requirement を REMOVED する

各 delta spec に `## REMOVED Requirements` を書き、既存 spec の全 requirement を列挙して削除する。archive 時に main spec から要件が消え、capability 自体がインベントリから外れる。

- 代替案 A: spec に「1回限り・実装削除済み」と注記して残す → 却下。`openspec list --specs` が現在の能力を表さないままになり、この change の目的を達成できないため。
- 代替案 B: main spec ファイルを直接削除する → 却下。OpenSpec の変更は delta 経由で行い、audit 履歴を change に残すため。

### 2. 履歴は archive に残す

`openspec/changes/archive/2026-11-27-stage-runtime-v1-folders/`、`2026-11-27-zip-runtime-v1-packages/`、`2026-11-27-create-runtime-v1-draft-release/` の proposal / design / tasks / spec delta は変更しない。各 REMOVED requirement の `Migration` に参照先を記載する。

### 3. 検証は spec 数の変化で確認する

削除前は7 spec、削除後は4 spec になる。`openspec validate --all --strict` が4件すべて pass することを最終ゲートとする。コードのテスト数は不変（76 unit + 2 integration）。

## Risks / Trade-offs

- [要件の履歴が main spec から消える] → archive の change artifacts に全履歴が残り、各 delta の Migration に参照先を明記する
- [将来リリース作業を repeat したくなったときに spec が無い] → その時点で新しい change を作成する。今回の削除は過去の完結した作業を対象に限定する
- [archive 時の sync で意図しない capability が消える] → 削除対象は3つだけとし、残る4 spec の ID をゲートで確認する

## Migration Plan

1. S1: 3 capability の delta spec を追加し、`openspec validate <change> --strict` で delta の形式を確認する
2. S2: `openspec sync` 相当の archive 後に main spec が4件になることを確認する。この change 自体は spec のみの変更で、コードの revert は不要
3. S3: 最終ゲート（validate 4件 pass / `cargo test` 76+2 不変）

## Open Questions

なし。
