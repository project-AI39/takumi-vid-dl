# Design

## Context

`新しいフォルダー/runtime-packages/` には6プラットフォームの検証済み staging があり、各 `runtime/` は必須8ファイルで構成される。Node.js は `v26.13.1`、FFmpeg / ffprobe は `9.0.2` に統一されている。現時点では ZIP、SHA256SUMS、集約 manifest は存在しない。

詳細な行動契約は `specs/runtime-packaging/spec.md` に定義する。

## Goals / Non-Goals

**Goals:**

- 6 ZIP の entry 構成とファイル内容を staging と一致させる。
- macOS / Linux ZIP で実行ファイルの Unix mode `0755` を保持する。
- ZIP とメタデータのハッシュを相互に検証できるようにする。
- 大きなバイナリをメモリへ全部読み込まず、ストリームで圧縮する。
- 検証失敗時は不完全な成果物を残さない。

**Non-Goals:**

- GitHub Releases へのアップロード
- CI / GitHub Actions
- staging や source archive の変更
- third-party ライセンス本文の自動的な法的判断
- Windows x64 以外の OS でのネイティブ実行

## Decisions

### 1. PowerShell 7 と .NET ZipArchive を使う

現在の環境には PowerShell 7 と .NET `System.IO.Compression.ZipArchive` があり、7-Zip と Python はない。ZIP 生成を `scripts/package-runtime-v1.ps1` に実装し、外部ツールを追加しない。

代替案は Windows Explorer の圧縮だったが、Unix mode を制御できないため不採用。7-Zip は適切だが、環境依存を増やすため不採用。

### 2. ZIP のルートは `runtime/`

各 `<platform>/runtime/` の内容を、ZIP 内では `runtime/<relative path>` として格納する。`<platform>` ディレクトリ自体は ZIP に含めない。entry 名は常に `/` 区切りに正規化する。

ディレクトリ entry は明示的に作らず、8ファイルの file entry だけを記録する。展開時にディレクトリは自動生成される。

### 3. 固定 metadata で再現可能な ZIP にする

entry はパス昇順で追加し、LastWriteTime は固定値 `2026-01-01T00:00:00Z` を使う。圧縮レベルは `Fastest` とし、既に圧縮済みの Node.js / FFmpeg バイナリで過剰な CPU を使わない。

同じ staging と script からは、同じ内容・順序・metadata の ZIP を生成する。

### 4. Unix mode を external attributes に明示する

Windows の NTFS では Unix mode を保持できないため、ZIP の external attributes に mode を書き込む。

- Unix 実行ファイル: regular file + `0755` = `0x81ED`
- Unix の LICENSE / manifest / 文書: regular file + `0644` = `0x81A4`
- Windows ファイル: DOS archive attribute のみを設定

`ExternalAttributes` には `mode << 16 | 0x20` を設定し、ZIP を読み戻して3実行ファイルの mode を検証する。

### 5. 一時ファイルと原子置換を使う

ZIP、SHA256SUMS、集約 manifest はまず `.tmp` ファイルとして生成し、全検証が成功した後に正式名へ置換する。処理失敗時は一時ファイルと一時展開ディレクトリを削除する。

これにより、途中失敗した ZIP がリリース候補として残ることを防ぐ。

### 6. 集約 manifest の形式

集約 manifest は schema version、runtime version、生成日時、プラットフォーム別の archive 情報を持つ。archive 情報にはファイル名、サイズ、SHA-256、runtime manifest の SHA-256、Node.js / FFmpeg / ffprobe の版を含める。

SHA256SUMS はファイル名昇順の標準形式とし、6 ZIP のみを列挙する。集約 manifest 自身のハッシュは SHA256SUMS に含めない。

### 7. 段階的な検証

検証は次の順で行う。

1. staging の6プラットフォーム、必須8ファイル、manifest JSON、バイナリハッシュを確認する。
2. ライセンス、SOURCE.md、THIRD_PARTY_NOTICES.txt の存在を確認する。
3. ZIP を生成し、entry 一覧と external attributes を読み戻して確認する。
4. ZIP の SHA-256 から SHA256SUMS と集約 manifest を生成する。
5. メタデータを再計算して照合する。
6. Windows x64 ZIP を一時展開し、3ツールの version を実行する。

third-party ライセンスの法的な充足性は自動判定せず、公開前に人間がレビューする。必須ファイルが欠ける場合は fail-fast する。

## Risks / Trade-offs

- [Unix mode の喪失] → external attributes に `0755` を明示し、ZIP 読み戻し時に検証する。
- [ZIP entry のパス区切りや階層ミス] → `/` に正規化し、全 entry が `runtime/` 配下であることを検証する。
- [大容量ファイルのメモリ消費] → `CopyTo` でストリーム転送し、バイナリ全体を byte array にしない。
- [古い ZIP の残存] → 毎回全成果物を再生成し、検証成功後に原子置換する。
- [生成時刻による再現性低下] → entry の LastWriteTime を固定する。
- [third-party ライセンス不足] → 必須通知ファイルを preflight で確認し、法的判断は人間レビューに委ねる。
- [Windows x64 以外を実行できない] → PE / ELF / Mach-O と manifest を検証し、他 OS の実行テストは公開前チェックリストとして残す。

## Migration Plan

既存の staging は変更しない。生成済み ZIP またはメタデータが存在する場合は、検証済みの新しい一時ファイルで置換する。ロールバックは生成した ZIP、SHA256SUMS、集約 manifest を削除し、script を再実行すればよい。

## Open Questions

なし。GitHub へのアップロード方法と third-party ライセンスの最終承認は、この change の外で人間が決定する。
