# Proposal

## Why

runtime-v1.0.0 の6 ZIP、SHA256SUMS、集約 manifest はローカルで検証済みだが、GitHub Releases にはまだ配置されていない。手動操作でも再現性と安全性を保ちながら、公開前に asset を確認できる draft release を作成する必要がある。

## What Changes

- `gh` CLI を使って `project-AI39/takumi-vid-dl` に draft release `runtime-v1.0.0` を作成する。
- 6プラットフォーム ZIP、`runtime-v1.0.0-SHA256SUMS`、`runtime-v1.0.0-manifest.json` の8 asset をアップロードする。
- アップロード前にローカル asset の存在・サイズ・SHA-256 を検証する。
- アップロード後に release が draft であること、tag 名、asset 名、asset 数、サイズを確認する。
- 既存 release / tag への上書きは行わず、衝突時は fail-fast する。
- release の公開、`--clobber`、CI、アプリ本体の変更は対象外とする。

## Capabilities

### New Capabilities

- `release-publishing`: 検証済みのローカル成果物を GitHub CLI で draft release へ安全に配置し、asset 構成とハッシュを確認する。

### Modified Capabilities

- なし

## Impact

- `scripts/` に draft release 作成用の PowerShell 処理を追加する。
- GitHub 上に draft release `runtime-v1.0.0` と8 asset を作成する。
- アプリのソースコード、CLI/TUI、既存 release、CI ワークフローには変更を加えない。
