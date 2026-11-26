# Proposal

## Why

ダウンロード済みの Node.js、FFmpeg、ffprobe は OS/ARCH 別の archive として混在しており、macOS 用 ZIP のファイル名だけではアーキテクチャの判別が困難です。ZIP 化を始める前に、検証済みの必要なファイルだけをプラットフォーム別へ整理し、ライセンスと取得元を失わない状態にする必要があります。

## What Changes

- `新しいフォルダー/runtime-packages/<platform>/runtime/` に6プラットフォーム分の整理済みディレクトリを作成する。
- 各ディレクトリへ Node.js 実行ファイルと `LICENSE`、FFmpeg / ffprobe 実行ファイルとライセンス・ソース情報を配置する。
- 各プラットフォームの `manifest.json` に、ツール名、版、取得元 URL、source archive の SHA-256、配置後バイナリの SHA-256 を記録する。
- npm、docs、ffplay、インストーラー用ファイルなど、yt-dlp 連携に不要なファイルを除外する。
- 既存の source archive は変更・削除しない。
- ZIP 圧縮、GitHub Releases へのアップロード、CI 自動化、アプリ本体の実装はこの change の対象外とする。

## Capabilities

### New Capabilities

- `runtime-staging`: 検証済みの外部ツールを、OS/ARCH ごとの実行可能な runtime ディレクトリへ整理し、ライセンスと取得元情報を保持する。

### Modified Capabilities

- なし

## Impact

- 対象は `新しいフォルダー/runtime-packages/` 以下のローカルステージング成果物のみ。
- アプリのソースコード、CLI/TUI の挙動、yt-dlp の更新処理、GitHub Actions には変更を加えない。
- 後続の ZIP 化と手動 GitHub Releases 公開が、同じ staging ディレクトリを入力として利用できるようになる。
