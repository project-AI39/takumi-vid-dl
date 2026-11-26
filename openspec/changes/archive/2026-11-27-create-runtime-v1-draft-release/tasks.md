# Tasks

## 1. preflight と script 骨格

- [x] 1.1 `scripts/create-runtime-v1-draft-release.ps1` を作成し、asset root、repo、tag、target branch、`-ValidateOnly`、`-WhatIf` を指定可能にする。既定値を `runtime-v1.0.0` / `project-AI39/takumi-vid-dl` / `main` とし、`Get-Help` と PowerShell 構文検証で確認する。
- [x] 1.2 6 ZIP、SHA256SUMS、集約 manifest の8ファイルを明示的に検証する処理を実装する。SHA256SUMS と集約 manifest が実 ZIP のハッシュ・サイズ・版と一致することを確認し、改ざんした一時コピーで非ゼロ終了することを検証する。
- [x] 1.3 `gh auth status`、repo scope、既存 release、remote tag の衝突確認を実装する。現在の `runtime-v1.0.0` は未作成であること、既存の `v0.1.0` を指定した場合は衝突で停止することを `-ValidateOnly` で確認する。

## 2. draft release 作成

- [x] 2.1 明示的な8 asset path と `--repo`、`--title`、`--notes`、`--target main`、`--draft` を使う `gh release create` 処理を実装する。`-WhatIf` で公開・clobber・latest 指定がコマンドに含まれないことを確認する。
- [x] 2.2 script を実行して draft release `runtime-v1.0.0` を作成し、8 asset をアップロードする。`gh release view` で draft、tag、asset 数8を確認する。

## 3. アップロード後検証

- [x] 3.1 `gh release view --json isDraft,tagName,assets` を解析し、`isDraft` が真、`tagName` が `runtime-v1.0.0`、asset 名一覧と各サイズがローカル8ファイルと一致することを検証する。不一致があれば非ゼロで終了することを確認する。
- [x] 3.2 release が draft のまま公開されていないこと、latest 指定や既存 release 変更が発生していないことを確認する。`git status` で CI・アプリ本体・既存 release 以外の変更がないことを確認する。

## Workflow follow-up

- third-party ライセンスと macOS / Linux ネイティブテストを人間がレビューする。
- 問題がなければ人間が draft release を公開する。
- レビュー後、この change を archive する。
