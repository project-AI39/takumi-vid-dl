# Design

## Context

現在の `run_ascii_lines` は 80 幅の枠・見出し・ドットリーダー・メーターを出力するが、起動時刻・モード・セクションタグ・結果時刻がなく、ユーザー提示のモックアップには届いていない。本 change で表示を全面的に刷新する。

## Goals / Non-Goals

**Goals:**

- モックアップどおりの 5 セクション構成とタグ付き行。
- 起動時刻と終了時刻をローカル時刻で表示。
- すべて追記行のみ・ASCII のみ・ANSI なし。
- 既存の bootstrap / download 処理と終了コードは変えない。

**Non-Goals:**

- yt-dlp 出力の解析・要約（raw のまま）。
- 引数なし TTY のフル画面 UI の変更。
- ANSI 色やカーソル移動の導入。

## Decisions

### 1. 80 文字固定幅

バナー・フッター・見出しの幅は 80 に固定する。既存の `ASCII_WIDTH` をそのまま使う。

### 2. 時刻の取得

`time` クレートの `OffsetDateTime::now_local()` を使い、`YYYY-MM-DD HH:MM:SS` で整形する。取得失敗時は `unknown` を出す。

### 3. Preflight の 8 行

bootstrap の `Stage::ALL` を順に `CHK` 行として出力する。各 stage に短いラベルと説明文を割り当てる。

### 4. RUNTIME の yt-dlp dir

`RuntimePaths` から `yt_dlp_dir`（または相当）を取得する。`ResultRow` には含まれないため、`run_legacy` からパスを渡すか、bootstrap 結果から得る。実装時に `Workspace` / `paths` を確認する。

### 5. LOG の raw 出力

yt-dlp の行は `LOG  | ` prefix を付けてそのまま出力する。解析しない。

### 6. RESULT の finished 時刻

bootstrap 完了時に `OffsetDateTime::now_local()` を記録し、RESULT 行に表示する。yt-dlp 完了後の最終 `Download status` 行は別途出す。

## Risks / Trade-offs

- RUNTIME の yt-dlp dir 取得方法は実装時に確認する必要がある。
- 80 幅を超える runtime path はそのままはみ出す（情報優先）。
- Preflight 8 行により出力が長くなるが、可読性を優先する。

## Open Questions

- なし
