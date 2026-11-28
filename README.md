# takumi-vid-dl

起動時にポータブルな Node.js / FFmpeg / yt-dlp を検証・配置し、配置済みの yt-dlp で動画をダウンロードする CLI です。

## 使い方

### 引数なし（bootstrap）

```text
takumi-vid-dl
```

runtime と yt-dlp を取得・検証して `<exe-dir>/.takumi-vid-dl/runtime/` へ配置し、4つのツールのバージョンを表示します。2回目以降は1日ごとに更新を確認します。

### ダウンロード

```text
takumi-vid-dl <URL> -- <yt-dlp 引数...>
```

例:

```text
takumi-vid-dl https://www.youtube.com/watch?v=VIDEO_ID -- --no-playlist -o "%(title)s.%(ext)s"
```

`--` より後の引数はシェルを介さず yt-dlp へそのまま渡されます。出力先や形式などの詳細は yt-dlp の引数で指定してください。

## 配置先

| 用途 | パス |
|---|---|
| 実行ファイル | `<exe-dir>/.takumi-vid-dl/runtime/` |
| state | `<exe-dir>/.takumi-vid-dl/bootstrap-state.json` |
| 一時ファイル | `<exe-dir>/.takumi-vid-dl/tmp/<run-id>/`（終了時に削除） |

## 終了コード

- `0`: bootstrap またはダウンロードが成功
- 非ゼロ: 失敗。理由が標準エラー出力に表示されます

## 開発

```text
cargo fmt --check
cargo build
cargo test
openspec validate --all --strict
```
