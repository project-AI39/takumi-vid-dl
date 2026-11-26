# Tasks

## 1. preflight と script 骨格

- [x] 1.1 packaging 前に6プラットフォームの `runtime/` を検証する処理を実装する。各ディレクトリが必須8ファイルを持ち、manifest JSON が解析でき、バイナリハッシュが一致し、ライセンス・SOURCE.md・THIRD_PARTY_NOTICES.txt が存在することを確認する。欠落または不一致があれば非ゼロで終了することを検証する。
- [x] 1.2 `scripts/package-runtime-v1.ps1` を作成し、staging root、output root、runtime version を指定可能にする。`Get-Help` で引数と既定版 `1.0.0` が表示され、PowerShell 7 で構文エラーがないことを確認する。

## 2. ZIP 生成

- [x] 2.1 `System.IO.Compression.ZipArchive` で8ファイルをストリーム転送し、entry 名を `runtime/` 配下の `/` 区切りに正規化する。entry をパス昇順・固定 LastWriteTime `2026-01-01T00:00:00Z` で生成することを、生成 ZIP の entry 一覧と metadata で確認する。
- [x] 2.2 macOS / Linux の3実行ファイルに Unix mode `0755`、その他ファイルに `0644` を external attributes として設定する。生成 ZIP を読み戻し、mode が期待値であることを確認する。
- [x] 2.3 ZIP とメタデータを `.tmp` ファイルへ書き、全検証成功後に正式名へ原子置換する。失敗時に一時ファイルが残らないことを、意図的な検証失敗で確認する。
- [x] 2.4 script を実行して `runtime-v1.0.0-windows-x64.zip`、`windows-arm64`、`linux-x64`、`linux-arm64`、`macos-x64`、`macos-arm64` の6 ZIP を生成する。6ファイルの存在と、各 ZIP の全 entry が `runtime/` 配下であることを確認する。

## 3. checksum と集約 manifest

- [x] 3.1 6 ZIP の SHA-256 を計算し、ファイル名昇順の `runtime-v1.0.0-SHA256SUMS` を生成する。`Get-FileHash` の再計算値と全6行が一致することを確認する。
- [x] 3.2 schema version、runtime version、生成日時、プラットフォーム別の ZIP ファイル名・サイズ・SHA-256・runtime manifest SHA-256・Node.js / FFmpeg / ffprobe の版を記録した `runtime-v1.0.0-manifest.json` を生成する。JSON として解析でき、6プラットフォーム分の情報が揃うことを確認する。
- [x] 3.3 SHA256SUMS、集約 manifest、実 ZIP のハッシュとサイズを相互に照合する。不一致が1件でもあれば非ゼロで終了することを検証する。

## 4. ZIP 検証とスモークテスト

- [x] 4.1 全6 ZIP を読み戻し、entry 数・パス・内容ハッシュ・Unix mode が staging と一致することを検証する。Windows ZIP には `.exe`、Unix ZIP には拡張子なしの実行ファイルだけが含まれることを確認する。
- [x] 4.2 Windows x64 ZIP を一時ディレクトリへ展開し、`node.exe --version`、`ffmpeg.exe -version`、`ffprobe.exe -version` を実行する。Node.js `v26.13.1`、FFmpeg / ffprobe `9.0.2` が出力され、すべて終了コード 0 であることを確認する。一時ディレクトリは削除する。
- [x] 4.3 packaging 前後の staging バイナリ・manifest・ライセンスのハッシュを比較し、staging と source archive が変更されていないことを確認する。
- [x] 4.4 `runtime-packages/` 直下のリリース候補が6 ZIP、SHA256SUMS、集約 manifest の8ファイルだけであることを確認する。GitHub 上の変更、CI ワークフロー、アプリ本体の変更が発生していないことを確認する。

## Workflow follow-up

- third-party ライセンスの最終レビューと、macOS / Linux のネイティブ展開テストを人間が確認する。
- 問題がなければ手動で GitHub Releases の `runtime-v1.0.0` へ8ファイルをアップロードする。
- レビュー後、この change を archive する。
