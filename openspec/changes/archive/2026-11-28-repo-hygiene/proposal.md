# Proposal

前提: `layout-normalization` が archive 済みで、spec 5件 / 32 requirements、unit 94件、active change 0 を基準とする。製品コード・spec・テストは変更しない。

## Why

リポジトリ全体を棚卸しすると、現在の CLI にとって不要なものが残っている。`src/` には過去のリファクタで空になったディレクトリが3つ、`openspec/changes/archive/` には `openspec new change` が作った scaffold README が6件、`archive/` には0バイトの README と `npm audit` 出力のゴミファイル、さらに ignored な旧 Tauri 同梱の 18MB yt-dlp バイナリがある。`.gitignore` には既に存在しない日本語ディレクトリの行も残っている。いずれも参照やgit管理の意味が無いことを確認済みで、削除しても挙動・履歴・契約は失われない。

## What Changes

- `src/bootstrap/` / `src/progress/` / `src/core/progress/` の空ディレクトリ3つを削除する（git 管理外）
- `openspec/changes/archive/2026-11-28-*/README.md` の scaffold 説明ファイル6件を削除する。同じ説明は各 `proposal.md` に残る
- `archive/README.md`（0 bytes）と `archive/src-tauri/2`（npm audit 出力）を削除する
- `archive/src-tauri/yt-dlp/yt-dlp.exe`（ignored、18MB）を削除する。新 CLI は配置済み yt-dlp を自前で取得するため不要
- `.gitignore` から `新しいフォルダー/` の行を削除する
- `archive/` のそれ以外のファイル、openspec の spec / archived change、src / tests のコードには触れない
- `target/` のビルド成果物は対象外（ローカルキャッシュなので `cargo clean` で別途対応可能）

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。ファイルの削除のみで外部挙動・spec は不変のため、`.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 削除（tracked）: README 8件、`archive/src-tauri/2`、`.gitignore` の1行
- 削除（ローカルのみ）: 空ディレクトリ3つ、ignored バイナリ1件（18MB）
- 検証: `cargo build` / `cargo test` / `openspec validate --all --strict` / 参照残り0件
- 効果: リポジトリの見通し改善と約18MBのローカル領域削減
