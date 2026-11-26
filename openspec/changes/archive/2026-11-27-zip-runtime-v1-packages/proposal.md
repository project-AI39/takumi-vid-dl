# Proposal

## Why

6プラットフォーム分の runtime staging は検証済みだが、手動 GitHub Releases 用の ZIP と checksum がまだない。ZIP ルート構成、Unix 実行権限、配置後ハッシュを固定して再現可能にパッケージ化する必要がある。

## What Changes

- `runtime-packages/` 配下の6プラットフォーム分 `runtime/` を読み取り、ZIP のルートが `runtime/` になる6 archive を作成する。
- macOS / Linux の Node.js、FFmpeg、ffprobe を ZIP 内で実行可能な `0755` として保存する。
- `runtime-v1.0.0-SHA256SUMS` と、各 ZIP のファイル名・サイズ・SHA-256・収録ツール版を記録する集約 `runtime-v1.0.0-manifest.json` を作成する。
- ZIP の entry 一覧、manifest ハッシュ、Unix mode、checksum を自動検証する。
- Windows x64 ZIP を一時展開し、Node.js / FFmpeg / ffprobe の `--version` を実行して確認する。
- staging と source archive は変更しない。GitHub へのアップロード、CI、アプリ本体の変更は対象外とする。

## Capabilities

### New Capabilities

- `runtime-packaging`: 検証済みの runtime staging から、OS/ARCH 別の ZIP、実行権限、checksum、集約 manifest を生成し、手動リリース可能な成果物を提供する。

### Modified Capabilities

- なし

## Impact

- `scripts/` にローカル ZIP パッケージング処理を追加する。
- `新しいフォルダー/runtime-packages/` に6 ZIP とリリース用メタデータを生成する。
- アプリのソースコード、CLI/TUI、yt-dlp 更新処理、GitHub Actions には変更を加えない。
