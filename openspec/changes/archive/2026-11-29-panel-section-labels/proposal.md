# Proposal

前提: `ratatui-download-sections` が archive 済みで、bootstrap とダウンロードは同じ幅144文字の ratatui パネルに表示されている。spec 5件 / 37 requirements、unit 127件を基準とする。

## Why

パネルのタグラインが `portable runtime bootstrap` で、bootstrap しか表していない。実際の CLI はポータブル runtime を使って動画をダウンロードするツールであり、目的と一致しない。また `Result` と `Download Result` という似た見出しが並び、どちらが bootstrap の値でどちらがダウンロードの結果か分かりにくい。

## What Changes

- タグラインを `portable runtime bootstrap` から `portable video downloader` へ変更する
- セクション名を次のように変更する（表示順は不変）

| 旧名 | 新名 | 内容 |
|---|---|---|
| `Progress` | `Bootstrap` | bootstrap の8段階 |
| `Result` | `Runtime` | platform / runtime directory / バージョン |
| `Summary` | `Status` | READY / FAILED と段階メーター |
| `Command` | `yt-dlp Command` | 実行コマンド |
| `Download` | `yt-dlp Output` | yt-dlp の出力（最大10描画行） |
| `Download Result` | `Download Status` | 警告／エラーと最終ラベル |

- 描画順、色、枠、幅、文字内容、状態遷移、終了コードは変更しない
- spec と UI テストの参照名だけを更新する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `cli-progress-display`: タグラインとセクション名の requirement を更新する
- `video-download`: 出力セクション名の requirement を更新する

## Impact

- 変更: `src/ui/render.rs` / `src/ui/tests.rs` / `README.md`
- spec delta: `openspec/changes/panel-section-labels/specs/cli-progress-display/spec.md` と `openspec/changes/panel-section-labels/specs/video-download/spec.md`
- 不変: 描画ロジック / 状態 / 色 / 幅 / 非 TTY 出力の内容 / 終了コード
- 検証: unit テストと実端末で新しい見出しが出ること、旧名が残らないこと
