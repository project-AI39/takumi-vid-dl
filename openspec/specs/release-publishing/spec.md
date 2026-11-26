# release-publishing Specification

## Purpose

検証済みの runtime ZIP とメタデータを GitHub CLI で draft release へ安全に配置し、公開前に asset 構成と整合性を確認できるようにする。

## Requirements

### Requirement: ローカル asset の preflight 検証

システムは GitHub へアクセスする前に、6 ZIP、SHA256SUMS、集約 manifest の8ファイルが存在し、SHA256SUMS と集約 manifest が実 ZIP のハッシュ・サイズと一致することを検証しなければならない（SHALL）。

#### Scenario: ローカル asset の不一致

- **WHEN** 必須 asset が欠ける、またはハッシュ・サイズが一致しない
- **THEN** 処理は GitHub API を呼び出さず、非ゼロで終了する

### Requirement: draft release の作成

システムは `project-AI39/takumi-vid-dl` に tag `runtime-v1.0.0`、title `Runtime v1.0.0`、draft 状態の release を作成しなければならない（SHALL）。

#### Scenario: 新規 draft release

- **WHEN** 同じ tag の release と remote tag が存在しない
- **THEN** `runtime-v1.0.0` の draft release が作成される

### Requirement: 8 asset のアップロード

システムは6プラットフォーム ZIP、SHA256SUMS、集約 manifest の正確な8ファイルを draft release へアップロードし、余分な asset を追加してはならない（SHALL NOT）。

#### Scenario: asset 一覧の確認

- **WHEN** アップロードが完了する
- **THEN** release の asset 名一覧がローカルの8ファイル名一覧と一致する

### Requirement: 既存 release との衝突回避

システムは既存 release または remote tag を上書き、削除、再作成してはならない（SHALL NOT）。`--clobber` を使用してはならない（SHALL NOT）。

#### Scenario: 既存 release が存在する場合

- **WHEN** `runtime-v1.0.0` の release または remote tag がすでに存在する
- **THEN** 処理は asset を変更せず、非ゼロで終了する

### Requirement: アップロード後の検証

システムは release が draft であること、tag 名、asset 数、asset 名、asset サイズを GitHub 側で確認しなければならない（SHALL）。

#### Scenario: GitHub 側の状態確認

- **WHEN** `gh release view` で作成後の release を取得する
- **THEN** `isDraft` が真、`tagName` が `runtime-v1.0.0`、asset が8件で、各サイズがローカルと一致する

### Requirement: 公開前の境界

システムは release を公開、latest に指定、または CI・アプリ本体を変更してはならない（SHALL NOT）。

#### Scenario: draft のまま終了

- **WHEN** 作成と検証が正常終了する
- **THEN** release は draft のまま残り、公開操作は行われない
