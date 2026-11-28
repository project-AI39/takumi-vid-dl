# Spec Delta

## ADDED Requirements

### Requirement: UTF-8 出力の既定化

ユーザーの argv に `--encoding` が無い場合、システムは yt-dlp の出力を UTF-8 に固定する引数をユーザー argv の前方へ追加しなければならない（SHALL）。指定がある場合は既定値を追加せず、ユーザー指定を優先しなければならない（SHALL）。検出は最初の `--` までに限り、設定ファイル内の指定は走査してはならない（SHALL NOT）。出力側のデコード方式は変更せず、yt-dlp が UTF-8 を出力することで文字化けを防がなければならない（SHALL）。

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
