# Spec Delta

## ADDED Requirements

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
