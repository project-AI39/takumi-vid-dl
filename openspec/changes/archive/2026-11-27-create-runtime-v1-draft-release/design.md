# Design

## Context

`gh` 2.98.0 はインストール・認証済みで、`project-AI39/takumi-vid-dl` の repo scope を持つ。remote の release は `v0.1.0` のみで、`runtime-v1.0.0` は未作成である。ローカルには検証済みの6 ZIP、SHA256SUMS、集約 manifest の8ファイルがある。

詳細な行動契約は `specs/release-publishing/spec.md` に定義する。

## Goals / Non-Goals

**Goals:**

- ローカル検証と GitHub 側の整合性確認を自動化する。
- draft 状態でのみ asset を配置し、公開前に人間が確認できるようにする。
- 既存 release / tag を上書きせず、再実行時は安全に停止する。
- 大きな ZIP をメモリへ読み込まず、`gh` の upload 処理へ委ねる。

**Non-Goals:**

- release の公開
- latest release への指定
- 既存 asset の削除・再アップロード
- CI / GitHub Actions
- アプリ本体や runtime staging の変更

## Decisions

### 1. PowerShell wrapper から gh を呼ぶ

`scripts/create-runtime-v1-draft-release.ps1` を作成し、ローカル検証、衝突確認、`gh release create`、事後検証を1つの入口にまとめる。GitHub API を直接実装せず、`gh` に認証・アップロード・release 作成を任せる。

代替案は `gh` コマンドを手動で打つだけだったが、asset 名の取りこぼしや公開状態の確認漏れを防げないため不採用。

### 2. 明示的な8ファイル一覧を使う

ZIP を wildcard で展開せず、6プラットフォーム名、SHA256SUMS、集約 manifest を明示的に組み立てる。これにより、同じディレクトリに別の ZIP が増えても意図しない asset をアップロードしない。

### 3. GitHub API の前にローカル preflight を行う

`gh release create` を実行する前に、次を確認する。

- 8ファイルがすべて存在する
- SHA256SUMS が6 ZIP の SHA-256 と一致する
- 集約 manifest が6 ZIP のファイル名・サイズ・SHA-256 と一致する
- 集約 manifest の runtime version が `1.0.0` である

不一致があれば `gh` を実行せず終了する。

### 4. release と remote tag の衝突を事前確認する

`gh release view runtime-v1.0.0` と `git ls-remote --tags origin refs/tags/runtime-v1.0.0` の両方で存在確認する。どちらかが存在すれば、上書き・削除・再作成をせず終了する。

`gh release create` は tag が存在しない場合、default branch から自動作成する。今回の tag は未作成なので、`--target main` を明示して main の現在のコミットを対象にする。`--verify-tag` は使わない。

### 5. 1回の gh release create で draft と8 asset を作る

次の形式で実行する。

```powershell
gh release create runtime-v1.0.0 `
  <8 explicit asset paths> `
  --repo project-AI39/takumi-vid-dl `
  --title 'Runtime v1.0.0' `
  --notes '<runtime contents and draft review notice>' `
  --target main `
  --draft
```

`--draft` を必ず付け、公開や latest 指定は行わない。`--clobber` は使わない。

### 6. gh release view --json で事後検証する

`gh release view runtime-v1.0.0 --repo project-AI39/takumi-vid-dl --json isDraft,tagName,assets` を取得し、次を照合する。

- `isDraft` が真
- `tagName` が `runtime-v1.0.0`
- asset が8件
- asset 名一覧がローカルと一致
- 各 asset サイズがローカルと一致

GitHub が digest を返す場合は補助情報として記録するが、必須検証には含めない。

### 7. 部分失敗時は draft を残して人間へ報告する

アップロード中に失敗した場合、draft や一部 asset が残る可能性がある。script は自動削除せず、draft URL と失敗箇所を報告して終了する。削除・再試行は人間が判断する。

再実行時は既存 draft / tag の衝突で停止するため、誤って `--clobber` することを防ぐ。

## Risks / Trade-offs

- [誤って公開される] → `--draft` を固定し、事後検証で `isDraft` を必須確認する。
- [意図しない tag が作られる] → remote tag を事前確認し、`--target main` を明示する。
- [wildcard による余分な asset] → 8ファイルを明示的な配列で渡す。
- [部分アップロード] → draft のまま残し、URL とエラーを報告して自動削除しない。
- [認証または権限不足] → `gh auth status` と repo scope を preflight で確認する。
- [大容量 ZIP のアップロード時間] → ローカルでファイルを読み込まず、`gh` にストリーム処理を任せる。

## Migration Plan

コードの deploy は不要で、script 実行時に GitHub draft release を作成する。誤った draft を作成した場合は、人間が内容を確認した後で draft と不要な tag を手動削除する。script は既存 release を自動変更しない。

## Open Questions

なし。release notes は runtime version、収録ツール、6プラットフォーム、draft レビュー待ちであることを記載する既定文を使う。
