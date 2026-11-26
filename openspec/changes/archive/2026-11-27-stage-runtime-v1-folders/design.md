# Design

## Context

`新しいフォルダー/` には Node.js v26.13.1 の6アーカイブ、BtbN FFmpeg の4アーカイブ、Martin Riedl FFmpeg / ffprobe の4アーカイブがすでに存在する。Node.js は公式 `SHASUMS256.txt`、BtbN は GitHub Release digest、Martin Riedl は配布元の SHA-256 と一致していることを確認済みである。`runtime-packages/` はまだ存在しない。

詳細な行動契約は `specs/runtime-staging/spec.md` に定義する。

## Goals / Non-Goals

**Goals:**

- 6プラットフォーム分の `runtime/` を、同じレイアウトで作成する。
- 必要な実行ファイル、ライセンス、取得元情報だけを選択的に配置する。
- macOS の紛らわしい ZIP 名を、ハッシュと Mach-O の CPU type で判定する。
- 各プラットフォームの manifest から source archive と配置後バイナリを追跡できるようにする。

**Non-Goals:**

- ZIP / tar.gz の作成
- SHA256SUMS の作成
- GitHub Releases へのアップロード
- CI / GitHub Actions の新設
- yt-dlp の取得・更新
- アプリ本体や CLI/TUI の実装

## Decisions

### 1. output root を source archive と分離する

出力は `新しいフォルダー/runtime-packages/` に限定し、source archive は元の場所に残す。これにより、 staging の失敗ややり直しで取得元を失うことを防ぐ。

代替案は source archive と同じ階層へ直接展開する方法だったが、ファイル名衝突と元ファイル変更のリスクがあるため不採用。

### 2. 完全展開ではなく allowlist 方式でコピーする

Node.js は実行ファイルと `LICENSE`、FFmpeg は `ffmpeg` / `ffprobe` とライセンス関連ファイルだけを対象にする。npm、docs、ffplay、インストーラー用ファイルは展開後の掃除に頼らず、最初から配置しない。

代替案は archive 全体を展開して不要ファイルを削除する方法だったが、容量・時間が増え、削除漏れの可能性があるため不採用。

### 3. プラットフォーム対応をファイル名だけで決めない

Node.js は公式ファイル名とハッシュ、BtbN は asset 名と GitHub digest、Martin Riedl は SHA-256 と Mach-O の CPU type を組み合わせて対応付ける。特に macOS は `(1)` 付き ZIP を ARM64、無印 ZIP を x64 として扱う。

### 4. ライセンスを各ツールディレクトリへ置く

Node.js は `node/LICENSE`、FFmpeg は `ffmpeg/LICENSE.txt` に配置する。macOS 用 ZIP にはライセンスが含まれないため、検証済みの BtbN `LICENSE.txt` を共通の GPLv3 ライセンスとして利用し、`ffmpeg/SOURCE.md` に Martin Riedl の正確な URL、版、ハッシュ、上流ソースを記録する。`ffmpeg/THIRD_PARTY_NOTICES.txt` には外部ライブラリが各自のライセンスに従う旨と FFmpeg のライセンス説明へのリンクを記載する。

ライセンス専用の別ディレクトリは作らない。ツールとライセンスの対応が一目で分かるため。

### 5. manifest は配置後に生成する

source archive のハッシュだけでなく、実際に `runtime/` へコピーしたバイナリの SHA-256 も計算して記録する。BtbN のように1 archive に ffmpeg と ffprobe が入っている場合は、同じ source 情報を両ツールから参照する。

manifest の基本形は次のとおり。

```json
{
  "schema_version": 1,
  "runtime_version": "1.0.0",
  "platform": "windows-x64",
  "tools": {
    "node": {
      "version": "v26.13.1",
      "path": "node/node.exe",
      "source_url": "...",
      "source_sha256": "...",
      "binary_sha256": "...",
      "license": "MIT"
    },
    "ffmpeg": {
      "version": "9.0.2",
      "path": "ffmpeg/ffmpeg.exe",
      "source_url": "...",
      "source_sha256": "...",
      "binary_sha256": "...",
      "license": "GPL-3.0"
    },
    "ffprobe": {
      "version": "9.0.2",
      "path": "ffmpeg/ffprobe.exe",
      "source_url": "...",
      "source_sha256": "...",
      "binary_sha256": "...",
      "license": "GPL-3.0"
    }
  }
}
```

Unix 系のバイナリには `unix_mode: "0755"` も記録する。Windows の NTFS 上では Unix mode を実際に付与できないため、ZIP 化フェーズで ZIP の external attributes に反映する。

### 6. リポジトリへのスクリプト追加は行わない

この change はローカルな一度限りの staging 作成に限定する。PowerShell / .NET / tar を使った一時的なコマンドで実行し、再利用スクリプトやワークフローは Git に追加しない。後続の ZIP 化で繰り返し必要になった時点で、スクリプト化を別 change として検討する。

### 7. 出力レイアウト

```text
runtime-packages/
  windows-x64/runtime/
    manifest.json
    node/node.exe
    node/LICENSE
    ffmpeg/ffmpeg.exe
    ffmpeg/ffprobe.exe
    ffmpeg/LICENSE.txt
    ffmpeg/SOURCE.md
    ffmpeg/THIRD_PARTY_NOTICES.txt
  windows-arm64/runtime/...
  linux-x64/runtime/...
  linux-arm64/runtime/...
  macos-x64/runtime/...
  macos-arm64/runtime/...
```

## Risks / Trade-offs

- [macOS の x64 / ARM64 取り違え] → source SHA-256 と Mach-O CPU type の両方を検証する。
- [不要ファイルの混入] → 完全展開せず、配置ファイルの allowlist でコピーする。
- [source archive の変更] → 読み取り専用で扱い、処理前後の SHA-256 を比較する。
- [macOS ライセンス欠落] → BtbN の GPLv3 ライセンスを共通配置し、Martin Riedl の source URL を `SOURCE.md` に記録する。
- [Windows 上で Unix 実行権限を設定できない] → manifest に `0755` を記録し、ZIP 化時に付与する。
- [他 OS のバイナリを Windows で実行できない] → この change ではハッシュ・形式・配置を検証し、ネイティブ実行テストは ZIP 化フェーズへ委ねる。
- [GPL  third-party 通知が不足する] → `THIRD_PARTY_NOTICES.txt` と上流ライセンス説明へのリンクを必須ファイルとして検証する。

## Migration Plan

既存の `runtime-packages/` は存在しないため、新規作成で対応する。処理が途中で失敗した場合は、部分的に作成された `runtime-packages/` のみを削除し、source archive を変更したまま再実行する。source archive はバックアップ不要の入力として保持する。

## Open Questions

なし。Unix 実行権限の実付与は ZIP 化フェーズで行うことが設計上の決定であり、この change をブロックしない。
