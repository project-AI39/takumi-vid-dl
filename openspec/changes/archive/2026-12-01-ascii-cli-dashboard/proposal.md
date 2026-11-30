# Proposal

## Why

現在の ASCII 表示は区切り見出しと整列を導入したが、起動時刻・モード・セクション構造・結果行の表現がまだ粗く、可読性に改善の余地がある。ユーザー提示のモックアップに沿って、追記行だけ・ASCII だけでよりモダンなダッシュボード表示へ刷新する。

## What Changes

- 80 文字の `=` で上下を囲むバナーにブランド名・バージョン・モード・起動時刻を表示する。
- セクション見出しを `+--- [ NAME ] ---...` 形式に統一し、`PREFLIGHT` / `RUNTIME` / `COMMAND` / `LOG` / `RESULT` の 5 セクションをこの順で出力する。
- PREFLIGHT は bootstrap の 8 段階を `CHK` 行で表示し、`[ OK ]` / `[ ERROR ]` を右揃えで揃える。
- RUNTIME は platform / runtime dir / yt-dlp dir / node / ffmpeg / ffprobe / yt-dlp を `ENV` 行で表示する。
- COMMAND は `CMD` 行で実行コマンドを 1 行表示する。
- LOG は yt-dlp の raw 行を `LOG` prefix で字下げせずに出力する。
- RESULT は `RES` 行で status と finished 時刻を表示する。
- 80 `=` のフッターで終える。
- すべて追記行のみ、ANSI 色・カーソル移動・再描画なし。

## Capabilities

### New Capabilities

- なし

### Modified Capabilities

- `cli-progress-display`: 引数あり起動の ASCII 表示をダッシュボード形式（バナー・5 セクション・タグ付き行・時刻）へ変更する。

## Impact

- `src/ui.rs`: `run_ascii_lines` と関連ヘルパーを全面的に書き換える。
- `src/app.rs`: 起動時刻の受け渡し（必要なら）。
- `README.md`: 表示例を更新する。
- 依存クレートの追加なし（`time` は既存）。
