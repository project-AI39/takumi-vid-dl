# runtime-bootstrap Specification

## Purpose

CLI 起動時に動作環境を判定し、署名付きリリースから取得した runtime と yt-dlp を検証済み・ポータブルな形で `<exe-dir>/.takumi-vid-dl/` 配下へ配置する。後続の CLI 処理は、この capability が揃えた実行ファイルだけを利用する。

## Requirements

### Requirement: プラットフォームの判定

システムは実行時の OS と CPU アーキテクチャから `windows-x64`、`windows-arm64`、`linux-x64`、`linux-arm64`、`macos-x64`、`macos-arm64` のいずれかを判定しなければならない（SHALL）。対象外の組み合わせでは、ダウンロードを開始せずに失敗を報告しなければならない（SHALL）。

#### Scenario: Windows ARM64 の判定

- **WHEN** Windows ARM64 で CLI を起動する
- **THEN** プラットフォームが `windows-arm64` として判定される

#### Scenario: 未対応プラットフォーム

- **WHEN** 6プラットフォームに含まれない OS/ARCH で起動する
- **THEN** 処理は非ゼロで終了し、ネットワークリクエストを送信しない

### Requirement: ダウンロード前の前提確認

システムはネットワークアクセス前に、実行ファイルの親ディレクトリへの書き込み権限、配置先ディレクトリ、asset 名の対応、チェックサム情報の取得元、state ファイルの読み書きを確認しなければならない（SHALL）。前提が不足していてはダウンロードを開始してはならない（SHALL NOT）。

#### Scenario: 書き込み権限の不足

- **WHEN** 実行ファイルの親ディレクトリに書き込めない
- **THEN** 処理はリクエストを送らず、不足している前提を報告して終了する

### Requirement: 単一設定ディレクトリ

システムは runtime、yt-dlp、state、ダウンロード用 tmp を `<exe-dir>/.takumi-vid-dl/` 配下にまとめなければならない（SHALL）。実行ファイルと同じディレクトリに追加の runtime ディレクトリを作成してはならない（SHALL NOT）。

#### Scenario: 起動後の配置

- **WHEN** bootstrap が完了する
- **THEN** 実行ファイルと同じディレクトリには実行ファイルと `.takumi-vid-dl/` だけが存在する

#### Scenario: 旧配置からの移行

- **WHEN** `<exe-dir>/runtime/` に旧配置が存在する
- **THEN** その内容は `.takumi-vid-dl/runtime/` へ移され、`<exe-dir>/runtime/` は残らない

### Requirement: runtime asset の取得と検証

システムは設定された GitHub release から、判定したプラットフォームの runtime ZIP、SHA256SUMS、集約 manifest を取得し、ZIP の SHA-256 とサイズを両方のメタデータと照合しなければならない（SHALL）。

#### Scenario: 整合する runtime asset

- **WHEN** 取得した ZIP のハッシュとサイズが SHA256SUMS と manifest の両方に一致する
- **THEN** その ZIP を展開対象として受け付ける

#### Scenario: ハッシュの不一致

- **WHEN** ZIP のハッシュまたはサイズがメタデータと一致しない
- **THEN** 処理は非ゼロで終了し、その ZIP を展開しない

### Requirement: コンポーネント単位の更新判定

システムは Node.js、FFmpeg、ffprobe の版を個別に比較し、更新が必要なコンポーネントだけを配置しなければならない（SHALL）。更新が不要なコンポーネントのファイルを変更してはならない（SHALL NOT）。

#### Scenario: FFmpeg のみが古い

- **WHEN** Node.js と ffprobe は同一版で FFmpeg のみが新版である
- **THEN** FFmpeg だけが更新され、Node.js と ffprobe のファイルは変更されない

#### Scenario: 全コンポーネントが最新

- **WHEN** 3コンポーネントすべてがローカル state と同一版である
- **THEN** いずれの実行ファイルも変更されない

### Requirement: runtime のポータブル配置

システムは初回配置または更新が必要なコンポーネントについて、検証済み ZIP の `runtime/` を `<exe-dir>/.takumi-vid-dl/` 配下へ展開し、Node.js と FFmpeg / ffprobe を配置しなければならない（SHALL）。Unix 実行ファイルの実行権限を保持し、検証後に一時ディレクトリから配置先へ移動しなければならない（SHALL）。

#### Scenario: 配置後の構造

- **WHEN** runtime の配置が完了する
- **THEN** `.takumi-vid-dl/runtime/node` と `.takumi-vid-dl/runtime/ffmpeg` が存在する

#### Scenario: 部分的な配置の防止

- **WHEN** 展開または検証の途中で失敗する
- **THEN** 不完全な `.takumi-vid-dl/runtime/` は配置先に残らず、既存の配置は変更されない

### Requirement: yt-dlp 更新確認の間隔制御

システムは GitHub への更新確認を前回チェック時から設定間隔未満では行わず、ローカル state を利用しなければならない（SHALL）。既定の間隔は1日とする。

#### Scenario: 間隔内の起動

- **WHEN** 前回チェックから1日未満で CLI を起動する
- **THEN** GitHub API へリクエストを送らず、ローカル state の yt-dlp を使用する

#### Scenario: 間隔超過後の起動

- **WHEN** 前回チェックから1日以上経過して CLI を起動する
- **THEN** yt-dlp nightly の最新 release を確認する

### Requirement: コンポーネント単位の更新 state

システムは Node.js、FFmpeg、ffprobe、yt-dlp ごとに `last_checked_at` と `last_updated_at` を保持しなければならない（SHALL）。`last_updated_at` は最新確認または更新成功時にのみ現在時刻へ進め、間隔内・取得失敗・検証失敗時は据え置かなければならない（SHALL NOT）。

#### Scenario: 間隔内は据え置き

- **WHEN** 前回チェックから1日未満で起動する
- **THEN** どのコンポーネントの `last_updated_at` も変更されない

#### Scenario: 最新であることを確認

- **WHEN** 1日経過後にチェックし、リリース側と同一版である
- **THEN** ダウンロードせず `last_updated_at` を現在時刻へ進める

#### Scenario: 更新に成功

- **WHEN** 1日経過後にチェックし、新版の取得と配置が成功する
- **THEN** 対象コンポーネントの `last_updated_at` を現在時刻へ進める

#### Scenario: 更新に失敗

- **WHEN** 取得、検証、または配置が失敗する
- **THEN** 対象コンポーネントの `last_updated_at` は変更されない

### Requirement: yt-dlp nightly の取得と検証

システムは `yt-dlp/yt-dlp-nightly-builds` の最新 release から、判定した OS/ARCH に対応する asset を選択し、そのチェックサムを検証したうえで `<exe-dir>/.takumi-vid-dl/runtime/yt-dlp/` へ配置しなければならない（SHALL）。

#### Scenario: 対応 asset の取得

- **WHEN** Windows x64 で最新 release を確認する
- **THEN** Windows x64 用の yt-dlp executable を選択し、チェックサム検証後に `.takumi-vid-dl/runtime/yt-dlp/` へ配置する

#### Scenario: asset の不在

- **WHEN** 判定したプラットフォームに対応する asset が release に存在しない
- **THEN** 処理は非ゼロで終了し、既存の yt-dlp を変更しない

### Requirement: 再取得の回避

システムはリリース側の版がローカル state と一致するコンポーネントについて、asset を再ダウンロードせずに既存ファイルを使用しなければならない（SHALL）。

#### Scenario: 同一版の再利用

- **WHEN** ローカル state の版とリリース側の版が一致する
- **THEN** 同じ asset を再取得せず、既存の実行ファイルを使用する

### Requirement: bootstrap の fail-fast

システムは取得、チェックサム検証、展開、配置のいずれかで失敗した場合、後続の bootstrap 段階へ進んではならず（SHALL NOT）、失敗した段階を特定できる形で報告しなければならない（SHALL）。

#### Scenario: 取得失敗

- **WHEN** ネットワークエラーまたは HTTP エラーで asset を取得できない
- **THEN** 処理は失敗した段階と対象 asset を報告し、非ゼロで終了する

#### Scenario: 任意の結果列での打ち切り

- **WHEN** 8つの段階それぞれに成功・失敗・スキップのいずれかの結果が与えられ、途中の段階が失敗する
- **THEN** その段階以降の処理は開始されず、後続の段階は未実行として確定する

#### Scenario: 最初の段階での失敗

- **WHEN** 最初の段階が失敗する
- **THEN** 後続の7段階はすべて未実行となり、完了段階数は0になる

#### Scenario: 最終段階での失敗

- **WHEN** 最後の段階が失敗する
- **THEN** 未実行の段階は存在せず、先行する段階の成功とスキップは完了段階数に残る

#### Scenario: スキップ後の継続

- **WHEN** ある段階がスキップされる
- **THEN** 後続の段階は実行され、スキップされた段階も完了段階数に数えられる

#### Scenario: 失敗時点の結果保持

- **WHEN** 途中の段階が失敗するまでにプラットフォームやバージョンの値が得られている
- **THEN** その値は結果に残り、失敗状態とエラー理由が完了状態とともに公開される

### Requirement: 一時成果物の完全なクリーンアップ

システムは bootstrap が成功した場合も失敗した場合も、取得した一時 ZIP、yt-dlp の一時ファイル、展開用ディレクトリの3種類をすべて削除しなければならない（SHALL）。いずれの種類も作業ディレクトリに残してはならない（SHALL NOT）。

#### Scenario: 成功時の全成果物削除

- **WHEN** 3種類の一時成果物が存在する状態で bootstrap が成功する
- **THEN** 3種類すべてが削除され、作業ディレクトリに残らない

#### Scenario: 失敗時の全成果物削除

- **WHEN** 3種類の一時成果物が存在する状態で後続の段階が失敗する
- **THEN** 3種類すべてが削除され、作業ディレクトリに残らない

#### Scenario: 全終了パスでの削除

- **WHEN** bootstrap のオーケストレーションが成功または失敗のどちらで終わる
- **THEN** 削除処理がオーケストレーションの終了経路で必ず実行される


### Requirement: 段階の前提欠落の明示

bootstrap の各段階は、前段階で取得・生成されるべき成果物が欠落している場合、それをスキップとして扱わず、欠落対象を特定できる理由を添えて失敗しなければならない（SHALL）。対象が最新であると判定されたことによるスキップは従来どおり実行しなければならない（SHALL）。前提欠落による失敗でも、一時成果物は削除されなければならない（SHALL）。

#### Scenario: 成果物が欠落している場合

- **WHEN** runtime checksum 段階で manifest、checksums、archive のいずれかが存在しない
- **THEN** その段階は欠落対象を含む理由で失敗し、後続段階は実行されず既存の配置は変更されない

#### Scenario: 更新不要によるスキップとの区別

- **WHEN** 前回チェックから間隔内で更新確認が不要と判定される
- **THEN** 対象段階はスキップとして扱われ、後続段階が続行される

#### Scenario: yt-dlp の tag 欠落

- **WHEN** yt-dlp の配置段階で release tag が存在しない
- **THEN** その段階は理由を添えて失敗し、yt-dlp の実行ファイルは変更されない