# runtime-staging Specification

## Purpose

検証済みの Node.js、FFmpeg、ffprobe を6プラットフォーム分の runtime ディレクトリに整理する。`STAGING_ROOT` は呼び出し側が指定する staging 出力のルートとする。

## Requirements

### Requirement: プラットフォーム別 staging ディレクトリ

システムは指定された `STAGING_ROOT` 配下に6プラットフォーム分の `<platform>/runtime/` を作成しなければならない（SHALL）。

#### Scenario: 6プラットフォームの作成

- **WHEN** staging 処理を実行する
- **THEN** `windows-x64`、`windows-arm64`、`linux-x64`、`linux-arm64`、`macos-x64`、`macos-arm64` の各ディレクトリに `runtime/` が存在する

### Requirement: ツール別の標準配置

各 `runtime/` は `node/` と `ffmpeg/` を持ち、Node.js 実行ファイルと `LICENSE`、FFmpeg / ffprobe 実行ファイルとライセンス・ソース情報をそれぞれ同じツールディレクトリ内に配置しなければならない（SHALL）。

#### Scenario: Windows ランタイムの配置

- **WHEN** Windows x64 の staging ディレクトリを確認する
- **THEN** `node/node.exe`、`node/LICENSE`、`ffmpeg/ffmpeg.exe`、`ffmpeg/ffprobe.exe`、`ffmpeg/LICENSE.txt` が存在する

#### Scenario: Unix ランタイムの配置

- **WHEN** Linux または macOS の staging ディレクトリを確認する
- **THEN** `node/node`、`node/LICENSE`、`ffmpeg/ffmpeg`、`ffmpeg/ffprobe`、`ffmpeg/LICENSE.txt` が存在する

### Requirement: source archive の整合性検証

システムは source archive を配置する前に SHA-256 を検証し（SHALL）、期待するハッシュと一致しない archive を staging の入力として使用してはならない（SHALL NOT）。

#### Scenario: ハッシュ不一致

- **WHEN** source archive の SHA-256 が期待値と異なる
- **THEN** 処理は失敗し、その archive からファイルを配置しない

### Requirement: OS/ARCH の対応付け

システムは Node.js と FFmpeg / ffprobe を対象プラットフォームのアーキテクチャに対応する archive から配置し、配置後の実行ファイルまたはメタデータでアーキテクチャを照合しなければならない（SHALL）。

#### Scenario: macOS ARM64 の選択

- **WHEN** macOS ARM64 の staging を作成する
- **THEN** ARM64 の Node.js、FFmpeg、ffprobe を配置し、x64 バイナリを混在させない

### Requirement: 取得元と配置結果の記録

各 `runtime/manifest.json` は schema version、runtime version、platform、各ツールの版、配置先、source URL、source archive の SHA-256、配置後バイナリの SHA-256、ライセンスを記録しなければならない（SHALL）。

#### Scenario: manifest の確認

- **WHEN** 任意のプラットフォームの `runtime/manifest.json` を読む
- **THEN** Node.js、FFmpeg、ffprobe の取得元と配置後ハッシュをプラットフォーム別に照合できる

### Requirement: 最小限の runtime 内容

staging は yt-dlp 連携に必要な実行ファイル、ライセンス、ソース情報、manifest だけを含まなければならない（SHALL）。npm、docs、ffplay、インストーラー用ファイルを含めてはならない（SHALL NOT）。

#### Scenario: 不要ファイルの除外

- **WHEN** staging ディレクトリの内容を検査する
- **THEN** `node_modules`、`doc`、`ffplay`、インストーラー用ファイルが存在しない

### Requirement: staging 処理中の入力保持

staging 処理は入力 source archive と `STAGING_ROOT` 外の既存ファイルを変更、移動、削除してはならない（SHALL NOT）。公開後のローカル整理はこの capability の対象外とする。

#### Scenario: 元ファイルの保持

- **WHEN** staging 作成が正常終了する
- **THEN** 入力 source archive は元の内容とパスのまま残る

### Requirement: ZIP 化前の境界

この capability は ZIP、checksum 一覧、GitHub Releases 用成果物を作成してはならない（SHALL NOT）。

#### Scenario: staging 完了時点

- **WHEN** staging 処理が完了する
- **THEN** 6プラットフォームの整理済みディレクトリは存在するが、ZIP ファイルとリリース用 checksum 一覧は存在しない
