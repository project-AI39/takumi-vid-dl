# Spec Delta

## ADDED Requirements

### Requirement: 認証情報マスクの対象外

システムは `--headers` と `--add-headers` の値をマスクせず、yt-dlp に合わせて全文表示しなければならない（SHALL）。`-u/-p` 系と `--password` 系のマスク対象は変更しない。

#### Scenario: ヘッダー指定の全文表示

- **WHEN** `--add-headers "Authorization: Bearer TOKEN"` を渡す
- **THEN** yt-dlp Command にはその値が全文表示される

## MODIFIED Requirements

### Requirement: JS ランタイム既定値の注入

ユーザーの argv に JavaScript ランタイムの指定が無い場合、システムは bootstrap が配置した Node.js を yt-dlp が利用できるようにする引数をユーザー argv の前方へ追加しなければならない（SHALL）。ユーザー argv に指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。指定の検出は最初の `--` までに限り、設定ファイル内の指定は走査してはならない（SHALL NOT）。この判定は CLI と GUI の両経路で同一でなければならない（SHALL）。

#### Scenario: 指定が無い場合

- **WHEN** `--no-playlist <URL>` で起動する
- **THEN** yt-dlp の argv は `--js-runtimes node:<配置先> --no-playlist <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--js-runtimes bun <URL>` で起動する
- **THEN** Node.js の既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: クリア指定がある場合

- **WHEN** `--no-js-runtimes <URL>` で起動する
- **THEN** Node.js の既定値は追加されず、yt-dlp の JavaScript ランタイムが無効化される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --js-runtimes` で起動する
- **THEN** `--` 以降は URL として扱われ、Node.js の既定値が追加される

#### Scenario: GUI 経路の同一判定

- **WHEN** GUI で `--ffmpeg-location <PATH>` を含むコマンドを実行する
- **THEN** CLI と同じ `--` 前走査で判定され、重複した既定値は追加されない

### Requirement: ffmpeg / ffprobe の既定場所の注入

ユーザーの argv に `--ffmpeg-location` が無い場合、システムは bootstrap が配置した ffmpeg と ffprobe のディレクトリを指す `--ffmpeg-location <配置先>` をユーザー argv の前方へ追加しなければならない（SHALL）。指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。ffmpeg と ffprobe は同一ディレクトリに配置され、yt-dlp はこの1つの指定で両方を解決する。検出は最初の `--` までに限り、設定ファイルは走査してはならない（SHALL NOT）。この判定は CLI と GUI の両経路で同一でなければならない（SHALL）。

#### Scenario: 指定が無い場合

- **WHEN** `-o out.mp4 <URL>` で起動する
- **THEN** yt-dlp の argv は `--ffmpeg-location <配置先> -o out.mp4 <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--ffmpeg-location <PATH> <URL>` で起動する
- **THEN** 配置済みディレクトリの既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: 同値形式の指定がある場合

- **WHEN** `--ffmpeg-location=<PATH> <URL>` で起動する
- **THEN** 既定値は追加されず、`--ffmpeg-location=<PATH>` がそのまま渡される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --ffmpeg-location` で起動する
- **THEN** `--` 以降は URL として扱われ、配置済みディレクトリの既定値が追加される

### Requirement: UTF-8 出力の既定化

ユーザーの argv に `--encoding` が無い場合、システムは yt-dlp の出力を UTF-8 に固定する引数をユーザー argv の前方へ追加しなければならない（SHALL）。指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。検出は最初の `--` までに限り、設定ファイル内の指定は走査してはならない（SHALL NOT）。出力側のデコード方式は変更せず、yt-dlp が UTF-8 を出力することで文字化けを防がなければならない（SHALL）。この判定は CLI と GUI の両経路で同一でなければならない（SHALL）。

#### Scenario: 指定が無い場合

- **WHEN** `-o out.mp4 <URL>` で起動する
- **THEN** yt-dlp の argv は `--encoding utf-8 -o out.mp4 <URL>` となる

#### Scenario: ユーザー指定がある場合

- **WHEN** `--encoding cp932 <URL>` で起動する
- **THEN** UTF-8 の既定値は追加されず、ユーザー指定がそのまま yt-dlp へ渡される

#### Scenario: 同値形式の指定がある場合

- **WHEN** `--encoding=cp932 <URL>` で起動する
- **THEN** UTF-8 の既定値は追加されず、`--encoding=cp932` がそのまま渡される

#### Scenario: 区切り以降は走査しない

- **WHEN** `<URL> -- --encoding` で起動する
- **THEN** `--` 以降は URL として扱われ、UTF-8 の既定値が追加される

#### Scenario: 日本語を含む出力

- **WHEN** cp932 ロケールの環境で日本語を含むファイル名をダウンロードする
- **THEN** 表示されるファイル名が文字化けせず、ディスク上のファイル名と一致する
