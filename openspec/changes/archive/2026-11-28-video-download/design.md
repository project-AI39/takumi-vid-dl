# Design

## Context

動機は `proposal.md` を参照。前提は `bootstrap-contract-gaps` が archive 済みで、`workspace.discover()` / `RuntimePaths` が配置済みツールの場所を提供していること。既存の `PhaseRunner` / `run_phase` は fail-fast と未実行段階の halt を提供し、`video.rs` は `DownloadStep::Prepare` 1段階の骨格だけを持つ。`Args::parse_from` の注入口は用意済みだが、URL 解釈は未実装。

bootstrap の表示はユーザー確認済みで不変でなければならない。新 capability の要件は `specs/video-download/spec.md` を参照。

## Goals / Non-Goals

**Goals:**

- 決定済みの入力契約 `URL -- <yt-dlp argv...>` を実装する
- 配置済み yt-dlp / ffmpeg / ffprobe だけを使ってダウンロードを実行する
- yt-dlp の出力を差分のない通常の行として届ける
- 既存の bootstrap・UI・spec を変更しない

**Non-Goals:**

- ダウンロード進捗を既存パネルへ統合する（`ProgressState` の一般化なし）
- 複数 URL、プレイリスト制御、出力先の自前管理（すべて yt-dlp 引数に委ねる）
- バイト進捗・パーセント表示
- state のアトミック書き込みや retry 方針の見直し

## Decisions

### 1. bootstrap の UI を先に終了し、その後に plain line を出す

`app::run()` は bootstrap の結果を得た直後に `drop(tx)` と `ui_task.await` を行い、最終パネルを確定させてから download phase を実行する。download phase のイベントは no-op sink へ送る。

```
Args -> bootstrap (UI panel) -> drop(tx) + join UI -> download (plain lines) -> exit
```

- 代替案 A: 同じ watch ストリームへ download イベントを流し、パネルに段階を追加する → 却下。`ProgressState` の一般化と spec 変更が必要で、YAGNI に反するため。
- 代替案 B: UI task を動かしたまま `println!` する → 却下。パネル再描画と行出力が競合し、シェルプロンプトが壊れるため。

### 2. 入力は argv のまま扱う

`Args::parse_from` は最初の引数を URL、`--` の後を yt-dlp 引数として保持する。文字列の連結やシェルパースは行わず、`Command::args()` へ配列のまま渡す。

- 代替案 A: 旧 Tauri 方式の `shlex::split(command_line)` → 却下。シェル文字列の解釈が復活し、引用符の扱いが環境依存になるため。
- 代替案 B: `-u` / `--url` などの自前フラグを追加 → 却下。yt-dlp 引数との衝突を新たに定義する必要があり、現状の用途には過剰なため。

### 3. プロセス起動と環境

yt-dlp のパスは `workspace.paths.ytdlp_exe(platform)` から取得する。子プロセスの PATH には配置済み ffmpeg / ffprobe のディレクトリを先頭に追加する（`std::env::join_paths` を使用）。ユーザー引数には `--ffmpeg-location` などを注入しない。

- 代替案 A: `--ffmpeg-location` を自動付与する → 却下。ユーザー引数を改変すると spec の「改変しない」に反するため。
- 代替案 B: 実行ファイルの親ディレクトリをカレントディレクトリにする → 却下。相対パスの意味が変わり、既存の配置契約と無関係な副作用が出るため。

### 4. 出力は行単位で正規化する

yt-dlp の stdout / stderr をチャンクで読み、`\n` と `\r` の両方を行区切りとして扱う。出力バッファが空でないときだけ改行付きで書き出し、bare CR を残さない。デコードは `String::from_utf8_lossy` を使う。`\n` と `\r` が連続する場合は空行を出さない。

- 代替案: `BufRead::lines()` を使う → 却下。`\r` 単独の進捗更新が行内に残り、非 TTY で bare CR になるため。

### 5. fail-fast は既存エンジンを再利用する

`DownloadStep` を `Prepare` と `Execute` の2段階に拡張する。`run_phase` が開始・確定・halt・部分 Result を担当し、no-op sink へ発行する。失敗は `app::run()` が `Err` として返し、`main` がエラーを表示する。download 専用の失敗処理を新規に作らない。

## Risks / Trade-offs

- [yt-dlp の大量の進捗行で出力が増える] → 行単位の正規化により制御可能な範囲に留める。バイト進捗の集約は行わない（spec が禁止するため）
- [非 UTF-8 出力] → `from_utf8_lossy` で置換し、cli が落ちないようにする
- [PATH 追加で既存の環境変数が長くなる] → `join_paths` を使い、区切り文字を OS に任せる
- [実プロセスの起動を unit test で覆えない] → argv 構築・PATH 構築・行正規化を純粋関数としてテストし、プロセス起動は実 TTY でユーザーが確認する
- [UI を先に閉じることで bootstrap の最終表示が欠ける] → `ui_task.await` を download 前に置き、最終描画の完了を保証する

## Migration Plan

1. S1: CLI 入力契約と純粋な argv 構築・テスト
2. S2: プロセス起動と PATH 環境、行出力の正規化
3. S3: download phase の2段階化と app の UI 順序変更
4. S4: capability spec / README、最終ゲート（既存 bootstrap の 6561 オラクルと TTY 表示の不変確認）

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。入力形式 `URL -- <yt-dlp argv...>` と、bootstrap 完了後の plain line 出力は `bootstrap-contract-gaps` の design で確定済み。
