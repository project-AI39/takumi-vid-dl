# Proposal

前提: `output-encoding-default` が archive 済みで、yt-dlp へは yt-dlp 形式の argv がそのまま渡され、出力は UTF-8 に固定されている。spec 5件 / 35 requirements、unit 106件を基準とする。

## Why

bootstrap はモダンなダッシュボード風パネルで表示されるが、ダウンロードは確定パネルの下に素の行が垂れ流しになっており見た目が統一されていない。また、実際に yt-dlp へ渡された引数（内部で追加した `--js-runtimes` / `--ffmpeg-location` / `--encoding utf-8` を含む）を利用者が確認できず、問題発生時に何が実行されたか分からない。エラーと警告の扱いも契約化されていない。

## What Changes

- bootstrap の `Summary` の後ろに `Command` / `Download` / `Result` の3セクションをこの順で追加する
- `Command` セクションは、実際に起動する yt-dlp の実行ファイルと全引数を折り返して全文表示する。ユーザー引数の順序・内容は変えない
- 表示用 argv は実行用 argv のクローンとし、`-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` とそれらの `=` 付き・短縮連結形（`-uVALUE` / `-u=VALUE` / `-pVALUE` / `-p=VALUE`）の値だけを `PRIVATE` に置き換える。実行用 argv はマスクしない
- `Download` セクションは yt-dlp の stdout / stderr の行を解析せず、届き次第そのまま下へ書き足す。メモリに全ログを保持せず、対話スクロールも入れない
- yt-dlp 由来の ANSI エスケープと bare CR は表示前に除去し、最後の行は改行で終わらせる
- `Result` セクションは `正常` / `問題あり（stderr N行）` / `エラー（exit code N）` のいずれかを表示する。`WARNING` と `ERROR` は区別せず、stderr の有無で判定する
- `WARNING` のみで yt-dlp が exit 0 の場合、CLI の終了コードは 0 を維持する。yt-dlp が非ゼロの場合のみ非ゼロで終了する
- 非 TTY ではパネルを出さず、従来の通常行に `Command` と `Result` の行を加えて出力する
- bootstrap の8段階集合・`render_panel`・`Summary`・argv の input 契約・終了コード契約は変更しない

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `video-download`: 出力を「bootstrap 確定後の素の行」から「Command / Download / Result セクション」へ変更し、マスクと問題報告を requirement 化する
- `cli-progress-display`: bootstrap の `Summary` の後ろにダウンロード表示セクションを追加できる requirement を追加する

## Impact

- 変更: `src/app.rs` / `src/ui.rs` / `src/video.rs` / `src/core/output.rs` / 各 tests / `README.md`
- spec delta: `openspec/changes/download-output-display/specs/video-download/spec.md` と `openspec/changes/download-output-display/specs/cli-progress-display/spec.md`
- 不変: bootstrap 8段階 / パネル意匠 / 非 TTY の段階行 / yt-dlp への argv そのもの / `--encoding utf-8` の既定化
- 既知の限界: シェルが入力時にエコーした内容は隠せない。`--headers` / `--add-headers` / `--client-certificate-password` は yt-dlp に合わせて全文表示する
- 検証: unit テストに加え、実ダウンロードで Command 全文・マスク・書き足し・Result 表示を確認する
