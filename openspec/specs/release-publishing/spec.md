# release-publishing Specification

## Purpose

検証済み runtime ZIP とメタデータを GitHub Releases へ配置し、draft レビュー、人が明示承認する公開、公開後の整合性確認を提供する。`RELEASE_TAG` はパッケージングと共通のリリース識別子とする。

## Requirements

### Requirement: ローカル asset の preflight 検証

システムは GitHub へアクセスする前に、6プラットフォーム ZIP、SHA256SUMS、集約 manifest の正確な8ファイルが存在し、SHA256SUMS と集約 manifest が実 ZIP のハッシュ・サイズと一致することを検証しなければならない（SHALL）。

#### Scenario: ローカル asset の不一致

- **WHEN** 必須 asset が欠ける、またはハッシュ・サイズが一致しない
- **THEN** 処理は GitHub API を呼び出さず、非ゼロで終了する

### Requirement: draft release の作成

システムは指定された repository、`RELEASE_TAG`、title、target branch で draft 状態の release を作成しなければならない（SHALL）。

#### Scenario: 新規 draft release

- **WHEN** 同じ tag の release と remote tag が存在しない
- **THEN** 指定された `RELEASE_TAG` の draft release が作成される

### Requirement: 8 asset のアップロード

システムは6プラットフォーム ZIP、SHA256SUMS、集約 manifest の正確な8ファイルを draft release へアップロードし、余分な asset を追加してはならない（SHALL NOT）。

#### Scenario: asset 一覧の確認

- **WHEN** アップロードが完了する
- **THEN** release の asset 名一覧がローカルの8ファイル名一覧と一致する

### Requirement: 既存 release との衝突回避

システムは既存 release または remote tag を上書き、削除、再作成してはならない（SHALL NOT）。`--clobber` を使用してはならない（SHALL NOT）。

#### Scenario: 既存 release が存在する場合

- **WHEN** 指定された `RELEASE_TAG` の release または remote tag がすでに存在する
- **THEN** 処理は asset を変更せず、非ゼロで終了する

### Requirement: アップロード後の draft 検証

システムはアップロード後に release が draft であること、tag、title、asset 数、asset 名、asset サイズを GitHub 側で確認しなければならない（SHALL）。

#### Scenario: GitHub 側の draft 状態確認

- **WHEN** `gh release view` でアップロード後の release を取得する
- **THEN** `isDraft` が真、`tagName` が指定された `RELEASE_TAG`、asset が8件で、各サイズがローカルと一致する

### Requirement: 人が明示承認する公開

システムは draft 作成・asset アップロード後に自動公開してはならない（SHALL NOT）。公開は人が内容を確認し、通常版または prerelease のいずれかを明示して承認した場合にのみ行うものとする（SHALL）。

#### Scenario: prerelease として承認される

- **WHEN** 人が prerelease として公開を承認する
- **THEN** release は `isDraft` が偽、`isPrerelease` が真の状態で公開される

#### Scenario: 公開が承認されない

- **WHEN** 人が公開を承認しない
- **THEN** release は draft のまま残り、公開操作は行われない

### Requirement: 公開後の検証

システムは公開後に `isDraft` が偽であること、tag、title、`isPrerelease`、`publishedAt`、asset 数、asset 名、asset サイズ、asset の SHA-256 digest を確認し、release notes が公開状態と収録内容と矛盾しないことを検証しなければならない（SHALL）。

#### Scenario: 公開状態と asset の照合

- **WHEN** 公開後の release を GitHub 側で取得する
- **THEN** `isDraft` が偽、`isPrerelease` が承認された種別と一致し、8 asset の名前・サイズ・SHA-256 digest がローカルと一致する

#### Scenario: メタデータの不整合

- **WHEN** release notes が draft や未公開を主張するなど、公開状態または収録内容と矛盾する
- **THEN** 処理は不整合を報告し、既存 release を自動削除・再作成しない

### Requirement: 手動運用の境界

この capability は CI ワークフロー、アプリ本体、OpenSpec archive を変更してはならない（SHALL NOT）。

#### Scenario: リリース処理の完了

- **WHEN** 公開と検証が正常終了する
- **THEN** GitHub Releases 上の状態だけが更新され、CI・アプリ本体・履歴記録には変更がない
