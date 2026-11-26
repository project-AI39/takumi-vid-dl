# runtime-staging Specification

## Purpose

検証済みの Node.js、FFmpeg、ffprobe を OS/ARCH ごとに整理し、後続の ZIP 化と手動リリースで利用できるランタイムディレクトリを提供する。

## Requirements

### Requirement: プラットフォーム別 staging ディレクトリ

システムは `新しいフォルダー/runtime-packages/` 配下に、Windows x64、Windows ARM64、Linux x64、Linux ARM64、macOS x64、macOS ARM64 の6ディレクトリを `runtime/` サブディレクトリ付きで作成しなければならない（SHALL）。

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

システムは Node.js と FFmpeg / ffprobe を対象プラットフォームのアーキテクチャに対応する archive から配置しなければならない（SHALL）。macOS ARM64 では Martin Riedl の `(1)` 付き ZIP、macOS x64 では無印 ZIP を使用しなければならない（SHALL）。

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

### Requirement: source archive の保持

システムは staging 作成時に既存の source archive を変更、移動、削除してはならない（SHALL NOT）。

#### Scenario: 元ファイルの保持

- **WHEN** staging 作成が正常終了する
- **THEN** `新しいフォルダー/` 直下の既存 source archive は元の内容とパスのまま残る

### Requirement: ZIP 化前の境界

この capability は ZIP、checksum 一覧、GitHub Releases 用成果物を作成してはならない（SHALL NOT）。成果物は後続の手動 ZIP 化の入力となる整理済みディレクトリに限定する。

#### Scenario: staging 完了時点

- **WHEN** staging 処理が完了する
- **THEN** 6プラットフォームの整理済みディレクトリは存在するが、ZIP ファイルとリリース用 checksum 一覧は存在しない
