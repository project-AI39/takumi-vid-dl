# Design

## Context

動機と範囲は `proposal.md` を参照。確定した事実は次のとおり。

- `src/ui/render.rs:19` の `TAGLINE` は `portable runtime bootstrap` で、bootstrap だけを表している
- 同じファイルの区切り見出しは `Progress` / `Result` / `Summary` / `Command` / `Download` / `Download Result`
- `Result` と `Download Result` は似た名前で、どちらが bootstrap の値でどちらがダウンロード結果か分かりにくい
- spec (`cli-progress-display` / `video-download`) と `src/ui/tests.rs` が旧名を参照している
- 描画順・色・幅144文字・状態遷移・終了コードは変更対象外

## Goals / Non-Goals

**Goals:**

- 各セクションが「どのフェーズの何か」を一発で表す名前にする
- タグラインを CLI の目的（動画ダウンロード）に一致させる
- spec とテストの参照名を実装と揃える

**Non-Goals:**

- 描画順・色・枠・幅・文字内容の変更
- 状態や終了コードの変更
- 非 TTY 出力の内容変更
- 機能追加

## Decisions

### 1. タグラインは目的を表す

`portable runtime bootstrap` を `portable video downloader` に変更する。runtime bootstrap は機能の一部であり、CLI の目的ではない。

### 2. bootstrap 側はフェーズ名で揃える

| 旧名 | 新名 | 理由 |
|---|---|---|
| `Progress` | `Bootstrap` | 8段階は bootstrap の段階だから |
| `Result` | `Runtime` | platform / パス / バージョンは実行環境の値だから |
| `Summary` | `Status` | READY / FAILED は全体の状態だから |

### 3. download 側は対象を明示する

| 旧名 | 新名 | 理由 |
|---|---|---|
| `Command` | `yt-dlp Command` | yt-dlp の起動コマンドだと分かるようにする |
| `Download` | `yt-dlp Output` | yt-dlp の出力エリアだと分かるようにする |
| `Download Result` | `Download Status` | bootstrap の `Status` と download の `Status` を対で置く |

### 4. シナリオ名は変更しない

spec の MODIFIED requirement は既存シナリオ名を保持する必要があるため、`#### Scenario:` の見出し文字列は変更しない。変更するのは requirement 本文と THEN 行のセクション名だけである。

- 代替案: シナリオ名も全部書き換える → 既存シナリオが欠落したと判定され、archive で既存内容が失われる。却下

### 5. 実装は定数とリテラルの置換だけ

`TAGLINE` 定数と `draw_divider` に渡す6つの文字列リテラルを差し替える。`render_panel` のロジック、`panel_height_with_download`、色・幅の計算は触らない。

## Risks / Trade-offs

- [シナリオ名に旧セクション名が残る] → OpenSpec の MODIFIED 制約によるもの。実際の表示名は requirement 本文と実装で新しい名前に統一される
- [利用者が旧名を期待している] → 表示名の変更のみで、操作・出力内容・終了コードは不変
- [幅144を超える見出し] → `yt-dlp Command` / `Download Status` は十分短く、既存の区切り描画に収まる

## Migration Plan

1. S1: spec delta を main spec へ sync し、UI テストを新名へ更新する。ゲート: fmt / build / test / validate
2. S2: 実端末で新しい見出しが出ることを確認する。ゲート: 旧名が残らず、描画順とプロンプトが不変

## Open Questions

なし。
