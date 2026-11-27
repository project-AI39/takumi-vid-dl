# runtime-version-reporting Specification

## Purpose

配置した Node.js、FFmpeg、ffprobe、yt-dlp が実際に起動できることをバージョンコマンドで確認し、長い出力を必要な範囲だけに絞って利用者へ提示する。

## Requirements

### Requirement: 全ツールのバージョン確認

システムは bootstrap が配置した Node.js、FFmpeg、ffprobe、yt-dlp に対して、それぞれのバージョンコマンドを実行しなければならない（SHALL）。

#### Scenario: 配置済みツールの確認

- **WHEN** bootstrap が正常に完了する
- **THEN** 4つのツールのバージョンコマンドがすべて実行される

### Requirement: 簡潔なバージョン表示

システムはバージョン出力のうち、Node.js と yt-dlp はその行を、FFmpeg と ffprobe は先頭行を表示しなければならない（SHALL）。複数行の詳細出力を画面に表示してはならない（SHALL NOT）。

#### Scenario: FFmpeg の出力

- **WHEN** `ffmpeg -version` が複数行を返す
- **THEN** 画面には先頭行だけが表示される

#### Scenario: yt-dlp の出力

- **WHEN** `yt-dlp --version` が版文字列を返す
- **THEN** 画面にはその版文字列だけが表示される

### Requirement: バージョン確認失敗の報告

システムはいずれかのバージョンコマンドが失敗した場合、対象ツール名と失敗内容を報告しなければならない（SHALL）。

#### Scenario: ffprobe の失敗

- **WHEN** ffprobe が非ゼロで終了する
- **THEN** 画面に ffprobe の失敗が表示され、bootstrap 全体は成功として扱われない
