# Tasks

## 1. 入力検証

- [x] 1.1 `新しいフォルダー/runtime-packages/` が未作成、または空であることを確認し、既存の user ファイルを上書きしない状態で開始する。`Test-Path` と配下のファイル一覧で確認する。
- [x] 1.2 Node.js 6ファイル、BtbN 4ファイル、Martin Riedl 4ファイルの SHA-256 を再計算し、公式 SHASUMS・GitHub digest・配布元 SHA-256 と一致することを確認する。不一致が1件でもあれば処理を中止する。
- [x] 1.3 Martin Riedl の `(1)` 付き ZIP が ARM64、無印 ZIP が x86_64 であることを、ZIP 内 Mach-O の CPU type で確認する。

## 2. staging 骨格と Node.js 配置

- [x] 2.1 `runtime-packages/` 配下に `windows-x64`、`windows-arm64`、`linux-x64`、`linux-arm64`、`macos-x64`、`macos-arm64` の各 `runtime/node/` と `runtime/ffmpeg/` を作成し、6プラットフォーム分のディレクトリ一覧で確認する。
- [x] 2.2 各 Node.js archive から実行ファイルと `LICENSE` だけを選択的に取り出し、Windows は `node/node.exe`、Unix は `node/node` へ配置する。配置後のファイル一覧と SHA-256 で確認する。
- [x] 2.3 Node.js の `node_modules`、npm、docs、インストーラー用ファイルが staging に存在しないことを再帰的に確認する。

## 3. FFmpeg / ffprobe 配置

- [x] 3.1 BtbN の Windows x64 / ARM64 / Linux x64 / ARM64 archive から `ffmpeg`、`ffprobe`、`LICENSE.txt` だけを選択的に配置し、対応する4ディレクトリのファイル一覧で確認する。
- [x] 3.2 Martin Riedl の macOS x64 / ARM64 archive から `ffmpeg` と `ffprobe` を配置し、source SHA-256 と Mach-O CPU type の対応が維持されていることを確認する。
- [x] 3.3 全6プラットフォームの `ffmpeg/LICENSE.txt` に GPLv3 ライセンスを配置し、`ffmpeg/SOURCE.md` に正確な source URL・版・source SHA-256・上流ソースを記録する。各ファイルの存在と URL の対応を確認する。
- [x] 3.4 全6プラットフォームの `ffmpeg/THIRD_PARTY_NOTICES.txt` を作成し、外部ライブラリが各自のライセンスに従う旨と FFmpeg のライセンス説明へのリンクが含まれることを確認する。
- [x] 3.5 staging 内に `ffplay`、`doc`、インストーラー用ファイルが存在しないことを再帰的に確認する。

## 4. manifest と最終検証

- [x] 4.1 各 `runtime/manifest.json` を生成し、schema version、runtime version、platform、Node.js / FFmpeg / ffprobe の版・配置先・source URL・source SHA-256・配置後バイナリ SHA-256・ライセンスを記録する。JSON としてパースできることと全配置先の存在を確認する。
- [x] 4.2 Unix 系4プラットフォームの manifest にある Node.js、FFmpeg、ffprobe の `unix_mode` が `0755` であることを確認する。Windows 上での実行権限付与は行わない。
- [x] 4.3 全6プラットフォームのファイル一覧を allowlist と照合し、必須ファイルだけが存在することを確認する。また、`runtime-packages/` 配下に ZIP と SHA256SUMS が存在しないことを確認する。
- [x] 4.4 source archive の処理後 SHA-256 を再計算し、処理前と一致することを確認することで、元ファイルが変更されていないことを検証する。
- [x] 4.5 Windows x64 staging の `node/node.exe --version`、`ffmpeg/ffmpeg.exe -version`、`ffmpeg/ffprobe.exe -version` を実行し、期待する版が出力されることを確認する。他 OS のネイティブ実行テストは ZIP 化フェーズへ委ねる。

## Workflow follow-up

- 計画と staging のレビュー後、この change を archive する。
- ZIP 圧縮、Unix 実行権限の ZIP 内保存、SHA256SUMS 作成、手動 GitHub Releases へのアップロードは別 change で計画する。
