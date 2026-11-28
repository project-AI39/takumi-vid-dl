# Design

## Context

動機は `proposal.md - Why` を参照。削除対象はすべて事前に読み取り確認済みである。

- 空ディレクトリ3件: 中身0件、git 管理外、コード / README / Cargo.toml からの参照0件
- archived scaffold README 6件: 見出しと説明のみで、同じ説明は各 `proposal.md` に存在
- `archive/README.md`: 0 bytes、`archive/src-tauri/2`: `npm audit` 出力1行、参照0件
- 18MB yt-dlp: `archive/src-tauri/.gitignore:8` で ignored、`git ls-files` 0件、新コードから `archive/` 参照0件
- `新しいフォルダー/`: ルート・再帰どちらにも存在しない

## Goals / Non-Goals

**Goals:**

- 不要なファイル・ディレクトリだけを削除し、リポジトリを見通しよくする
- 削除前に各対象の安全性を証拠付きで確認する

**Non-Goals:**

- `archive/` 全体の削除（旧 Tauri の履歴として意図的に残す）
- `openspec/specs/` と `openspec/changes/archive/` の change 履歴の削除
- `src/` / `tests/` のコード・テストの変更
- `target/` の削除（ローカルビルドキャッシュなので別途 `cargo clean` で対応）

## Decisions

### 1. 削除は「参照0件」を確認した項目だけに限定する

各対象について git 管理状態と参照の有無を確認し、1つでも参照があれば対象外にする。今回の全項目で参照は0件だった。

- 代替案: `archive/` ごと消す → 却下。意図的に残した移行履歴を捨てるため。
- 代替案: まとめて `Remove-Item -Recurse -Force` する → 却下。対象を限定できないため。

### 2. archived change の scaffold README は削除する

`openspec new change` が自動生成する README は、change の見出しと説明を繰り返しただけである。同じ情報は各 `proposal.md` に残るため、README を消しても決定履歴は失われない。

- 代替案: 残す → 却下。scaffold 由来のノイズで、`proposal.md` と二重管理になるため。

### 3. ignored な 18MB バイナリはローカル削除する

`archive/src-tauri/yt-dlp/yt-dlp.exe` は git 管理外で、旧 Tauri が同梱していたもの。新 CLI は bootstrap で配置済み yt-dlp を取得するので不要である。削除しても git 履歴には影響しない。

- 代替案: 残す → 却下。18MB のローカル領域を占めるだけで、現行機能から参照されないため。

### 4. 古い gitignore 行を消す

`新しいフォルダー/` は過去の手動手順の名残で、ディレクトリ自体が存在しない。行を消しても ignore 挙動は変わらない。

### 5. 挙動不変の確認

削除後も `cargo build` / `cargo test` / `openspec validate --all --strict` が通ることを確認する。spec は変更しない。

## Risks / Trade-offs

- [tracked ファイルの削除を取り消したい] → git 履歴から復元可能（commit 前なら `git checkout -- <path>`）
- [ignored バイナリを消して旧 Tauri を動かしたくなる] → 旧 Tauri は現行 CLI ではないため想定外。必要なら旧リリースから再取得する
- [削除漏れで空ディレクトリが残る] → 構成監査で `src/` 配下の空ディレクトリ0件を確認する

## Migration Plan

1. S1: tracked ファイル（README 8件、`archive/src-tauri/2`、`.gitignore`）を削除し、git status で差分を確認する
2. S2: ローカルの空ディレクトリ3つと ignored バイナリを削除し、構成監査と最終ゲートを行う

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。
