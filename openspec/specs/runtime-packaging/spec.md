# runtime-packaging Specification

## Purpose

検証済みの runtime staging を、手動 GitHub Releases で配布できる ZIP と checksum・集約 manifest へ変換し、展開後の構成と実行権限を保証する。

## Requirements

### Requirement: プラットフォーム別 ZIP の生成

システムは Windows x64、Windows ARM64、Linux x64、Linux ARM64、macOS x64、macOS ARM64 の6 ZIP を `runtime-v1.0.0-<platform>.zip` として生成し、各 ZIP のルートを `runtime/` にしなければならない（SHALL）。

#### Scenario: ZIP のルート構成

- **WHEN** 任意のプラットフォーム ZIP の entry 一覧を確認する
- **THEN** 全 entry が `runtime/` 配下にあり、プラットフォーム名の上位ディレクトリが含まれない

### Requirement: Unix 実行権限の保持

macOS / Linux ZIP 内の `runtime/node/node`、`runtime/ffmpeg/ffmpeg`、`runtime/ffmpeg/ffprobe` は Unix mode `0755` を保持しなければならない（SHALL）。

#### Scenario: Unix 実行ファイルの mode

- **WHEN** macOS または Linux ZIP の external attributes を検査する
- **THEN** 3つの実行ファイルが `0755` として記録されている

### Requirement: checksum と集約 manifest の生成

システムは6 ZIP の SHA-256 とファイルサイズを記録した `runtime-v1.0.0-SHA256SUMS` と、各 ZIP のファイル名・SHA-256・サイズ・収録ツール版を記録した `runtime-v1.0.0-manifest.json` を生成しなければならない（SHALL）。

#### Scenario: リリースメタデータの照合

- **WHEN** 生成された ZIP の SHA-256 を再計算する
- **THEN** SHA256SUMS と集約 manifest の値が両方とも一致する

### Requirement: staging の不変性

パッケージング処理は staging と source archive を変更、移動、削除してはならない（SHALL NOT）。

#### Scenario: 元ファイルの保持

- **WHEN** ZIP とメタデータの生成が正常終了する
- **THEN** 6プラットフォームの staging と既存 source archive が元の内容とパスのまま残る

### Requirement: パッケージ検証の fail-fast

システムは ZIP entry 一覧、manifest ハッシュ、checksum、Unix mode の検証に失敗した場合、不完全な成果物を公開可能な状態として提示してはならない（SHALL NOT）。

#### Scenario: ハッシュまたは構成の不一致

- **WHEN** ZIP の entry、ハッシュ、checksum、Unix mode のいずれかが期待値と異なる
- **THEN** 処理は非ゼロで終了し、不一致箇所を報告する

### Requirement: Windows x64 の展開後スモークテスト

システムは Windows x64 ZIP を一時ディレクトリへ展開し、Node.js、FFmpeg、ffprobe の version 出力を確認しなければならない（SHALL）。

#### Scenario: Windows x64 ZIP の実行確認

- **WHEN** 展開した `node.exe --version`、`ffmpeg.exe -version`、`ffprobe.exe -version` を実行する
- **THEN** Node.js `v26.13.1`、FFmpeg / ffprobe `9.0.2` が出力され、すべて終了コード 0 で終了する

### Requirement: 手動リリース境界

この capability は GitHub Releases へのアップロード、CI ワークフロー、アプリ本体の変更を行ってはならない（SHALL NOT）。

#### Scenario: ローカル成果物の完了

- **WHEN** パッケージング処理が完了する
- **THEN** ローカルに6 ZIP、SHA256SUMS、集約 manifest が存在し、GitHub 上の変更は発生しない
