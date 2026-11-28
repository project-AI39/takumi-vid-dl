# Design

## Context

動機と範囲は `proposal.md` を参照。実測で確定した事実は次のとおり。

- 実ダウンロードは成功し、`[jsc:node] Solving JS challenges using node` が出た。Node.js 既定値は有効
- ディスク上のファイル名は `【Blue Archive⧸MMD】...`（U+3010）で正しいが、画面は `?yBlue ArchiveMMD?zZaako~` だった
- yt-dlp の生出力バイトを cp932 としてデコードすると `【` が得られ、UTF-8 として読むと U+FFFD になる
- `PYTHONIOENCODING=utf-8` / `PYTHONUTF8=1` は PyInstaller 版 yt-dlp では効かなかった
- `chcp 65001` / `chcp 932` / PowerShell `[Console]::OutputEncoding` / `LANG=ja_JP.UTF-8` は pipe のバイト列を変えず、すべて無効だった
- Rust の Windows stdout は UTF-8 を UTF-16 に変換して `WriteConsoleW` を呼ぶ（`library/std/src/sys/stdio/windows.rs`）。cp932 の生バイト中継は panic または置換になる
- `chcp` は Rust プロセス起動前後で 932 のままだった（Rust がコードページを変更しない）
- `--encoding utf-8` は生の yt-dlp と CLI の両方で有効。`【` が正しく出力され、ESC は0件だった
- yt-dlp の `--encoding` は experimental（README:827）だが、bootstrap が固定した nightly では利用可能
- 旧 Tauri 実装は `chardetng` + `encoding_rs` で出力後に推測デコードしていた（`archive/src-tauri/src/lib.rs:1,443-464`）

## Goals / Non-Goals

**Goals:**

- OS・シェル・端末・ロケールに依らず、yt-dlp の出力を UTF-8 に固定する
- ユーザーが明示的に指定した `--encoding` を優先する
- 既存の出力行契約（ANSI / bare CR なし、最終行改行）を維持する

**Non-Goals:**

- `LineSink` のバイト列化、raw バイト中継（Windows で破綻するため）
- `encoding_rs` / `chardetng` の依存追加（推測より source 固定を優先するため）
- `chcp` / `[Console]::OutputEncoding` / `LANG` の操作（pipe のバイトを変えないため）
- bootstrap / UI パネル / `cli-foundation` の変更
- `-U` / `--update-to` など既知の既存項目への手入れ

## Decisions

### 1. source 側で UTF-8 に固定する

yt-dlp へ `--encoding utf-8` を渡す。CLI 側は既存の `from_utf8_lossy` をそのまま使う。

- 代替案: raw バイト中継 → Rust が UTF-8 として UTF-16 変換するため Windows コンソールで panic / 置換。却下
- 代替案: `chcp 65001` → 子の pipe 出力は不変。実測で無効。却下
- 代替案: PowerShell `OutputEncoding` → 既に U+FFFD 化された後のバイトを操作するだけ。却下
- 代替案: `LANG` → Windows Python は参照しない。Unix でも locale 依存で非決定的。却下
- 代替案: `chardetng` 自動判定 → 動くが推測であり混在入力で誤判定余地がある。依存も増える。却下

### 2. ユーザー指定があれば既定値を入れない

`--encoding` / `--encoding=...` を argv から走査し、見つかった場合は UTF-8 既定値を追加しない。最初の `--` で走査を終了し、設定ファイルは走査しない。

- 単一値オプションなので、ユーザー引数が後ろにあれば後勝ちになる
- yt-dlp は設定ファイルを CLI 引数より先に読むため、CLI 側の既定値は設定ファイルの指定に勝つ
- ユーザーが `--encoding cp932` を明示した場合はその意図を尊重し、文字化けが戻る可能性は説明する

### 3. 出力側は変更しない

`core/output::LineSink` / `infra/process.rs` の行分割と `from_utf8_lossy` はそのまま使う。実ダウンロードで `--color always` を付けても ESC は0件だったため、ANSI 禁止契約は維持できる。

### 4. 依存を増やさない

既存 crate だけで実装する。新しいビルド対象プラットフォームを増やさない。

## Risks / Trade-offs

- [`--encoding` が experimental] → bootstrap が固定した nightly で動作確認済み。未知の版では起動時に yt-dlp がエラーを返すが、その場合は失敗として報告される
- [ユーザーが非 UTF-8 を明示した場合に文字化けする] → ユーザーの明示的な上書きなので尊重する。README に注意を記載する
- [設定ファイル内の `--encoding` は検出できない] → CLI 引数の方が後に解釈されるため既定値が勝つ。検出が必要な場合はユーザーが CLI で指定する
- [ANSI が将来の yt-dlp 版で出る可能性] → 今回は実測で ESC 0件。必要なら別 change で出力側の堅実化を検討する

## Migration Plan

1. S1: `cli.rs` の走査と `video.rs` の既定値を更新し、 unit テストを追加する。ゲート: fmt / build / test / validate
2. S2: README を更新し、非 TTY / TTY / 実ダウンロード（日本語ファイル名）を確認する。ゲート: ANSI・bare CR なし、日本語が正しく表示されること

各 step は1 commit とし、ゲート失敗時はその commit を revert する。実ダウンロードの受入はユーザー確認に委ねる。

## Open Questions

なし。
