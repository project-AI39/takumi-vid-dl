# Proposal

前提: `ytdlp-argv-passthrough` が archive 済みで、引数は yt-dlp へそのまま渡される。実ダウンロードと `--color always` の受入確認も完了している。`video-download` は現在6 requirements。

## Why

実ダウンロードは成功したが、日本語ファイル名が画面上 `?yBlue ArchiveMMD?zZaako~` と文字化けした。ディスク上の実ファイル名は正しい。原因は yt-dlp が日本語 Windows の pipe へ cp932 で出力する一方、CLI が `String::from_utf8_lossy` で UTF-8 として読むためである。

`chcp 65001` / `chcp 932` / PowerShell の `[Console]::OutputEncoding` / `LANG` はすべて実測で無効だった。これはシェルや端末が管のバイト列を変えないためである。また Rust の Windows stdout は UTF-8 を UTF-16 へ変換して `WriteConsoleW` を呼ぶため、cp932 の生バイトをそのまま中継する方式も使えない。旧 Tauri 実装の `chardetng` による推測デコードは動くが、推測である点で決定的ではない。

## What Changes

- `src/cli.rs` の走査に `--encoding` / `--encoding=...` を追加し、ユーザー指定があれば既定値を入れないようにする
- `video.rs` のランタイム既定値に `--encoding utf-8` を追加する。`--js-runtimes` / `--ffmpeg-location` と同じくユーザー argv の前方にだけ置く
- 出力側（`LineSink` / `infra/process.rs`）は変更しない。子プロセスが UTF-8 を出すため、既存の `from_utf8_lossy` で正しくデコードできる
- `chcp` / `OutputEncoding` / `LANG` の操作、`encoding_rs` / `chardetng` の依存追加は行わない
- README に出力が UTF-8 に固定されることと、`--encoding` で上書きできることを記載する
- `video-download` に UTF-8 出力の既定化 requirement を追加する

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

- `video-download`: yt-dlp の出力符号を既定で UTF-8 に固定し、ユーザー指定を優先する requirement を追加する

## Impact

- 変更: `src/cli.rs` / `src/cli/tests.rs` / `src/video.rs` / `src/video/tests.rs` / `README.md`
- spec delta: `openspec/changes/output-encoding-default/specs/video-download/spec.md`
- 不変: bootstrap / UI パネル / `cli-foundation` / `LineSink` / 出力の ANSI・bare CR 契約
- 検証: 日本語ファイル名のダウンロードで `【` が正しく表示されること。非 TTY / TTY と `cargo test` は既存どおり
- 注記: `--encoding` は yt-dlp 側で experimental とされている。bootstrap が固定した nightly では利用可能であることを確認済み
