# Spec Delta

## REMOVED Requirements

### Requirement: プラットフォーム別 ZIP の生成

**Reason**: 2026-11-27 の1回限りリリース作業の手順であり、対応スクリプト `scripts/package-runtime-v1.ps1` は commit `6130217` で削除済み。現行 CLI が満たす挙動ではない。
**Migration**: 履歴は `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。再度必要になった場合は新しい change で要件を定義し直す。

### Requirement: Unix 実行権限の保持

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。

### Requirement: checksum と集約 manifest の生成

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。

### Requirement: staging の不変性

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。

### Requirement: パッケージ検証の fail-fast

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。

### Requirement: Windows x64 の展開後スモークテスト

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。

### Requirement: 手動リリース境界

**Reason**: 上記と同じ1回限りの packaging 手順で、実装はリポジトリに残っていない。
**Migration**: `openspec/changes/archive/2026-11-27-zip-runtime-v1-packages/` を参照。
