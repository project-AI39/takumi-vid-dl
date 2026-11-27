# Design

## Context

現行 CLI は `src/main.rs` が `Hello, world!` を出力するだけである。旧 Tauri GUI の `archive/src-tauri/src/lib.rs` には yt-dlp nightly の取得ロジックがあるが、OS のみの判定、`current_dir()` 基準の配置、チェックサム未検証、最終ファイルへの直接書き込みといった問題がある。Node.js / FFmpeg の runtime 取得処理は旧 GUI には存在せず、公開済み `runtime-v1.0.0` 資産を新しいクライアント側で取得・検証する必要がある。動機と範囲は `proposal.md`、振る舞いは各 spec delta を参照する。

## Goals / Non-Goals

**Goals:**

- 引数なし起動で、 preflight 段階をすべて終えてから取得を始める。
- runtime と yt-dlp をコンポーネント単位で確認し、更新が必要なものだけを検証済み・ポータブルに配置する。
- ダウンロード中も更新し続ける、全画面を占有しない進捗画面を表示する。
- 配置したツールのバージョンを簡潔な形で表示する。

**Non-Goals:**

- 動画のダウンロード処理そのもの。
- TUI の本格的な画面遷移やキー操作。
- GitHub Releases の作成・更新・削除。
- `archive/` の旧 Tauri / GUI コードの変更。

## Decisions

### 1. 起動処理を段階状態機として実装する

```text
start
  |
  v
[preflight] --> fail: report & exit
  |
  v
[platform detect]
  |
  v
[runtime acquire] --> [yt-dlp acquire] --> [verify versions] --> done
```

各段階は `Stage` enum と `StageStatus` を持ち、UI へ状態変更イベントを送る。旧 GUI の `checkTools()` のように取得直前に準備を行うのではなく、`main()` の起動シーケンスで先に preflight を完了させる。

### 2. 配置先は `current_exe().parent()` に固定する

```text
<exe-dir>/
  takumi-vid-dl(.exe)
  .takumi-vid-dl/
    bootstrap-state.json
    tmp/
    runtime/
      manifest.json
      node/
      ffmpeg/
      yt-dlp/
        yt-dlp(.exe)
```

<preflight> は `app_root = <exe-dir>/.takumi-vid-dl` を共通基準として公開し、runtime・state・tmp のすべてをそこに配置する。旧コードの `std::env::current_dir()` は作業ディレクトリによって配置先が変わるため使用しない。実行ファイルと同じディレクトリに追加のディレクトリを作らず、取得物・state・tmp を `.takumi-vid-dl/` に集約する。ZIP は `<exe-dir>/.takumi-vid-dl/` を基準に展開し、ZIP ルートの `runtime/` をそのまま配置する。yt-dlp も Node.js / FFmpeg と同じ `.takumi-vid-dl/runtime/yt-dlp/` に置く。

### 3. OS/ARCH と asset の対応を明示する

Rust の `std::env::consts::OS` と `ARCH` から6プラットフォームを判定する。`ARCH` は `x86_64` と `aarch64` を扱う。

| platform | runtime ZIP suffix | yt-dlp nightly asset |
|---|---|---|
| `windows-x64` | `windows-x64.zip` | `yt-dlp.exe` |
| `windows-arm64` | `windows-arm64.zip` | `yt-dlp_arm64.exe` |
| `linux-x64` | `linux-x64.zip` | `yt-dlp_linux` |
| `linux-arm64` | `linux-arm64.zip` | `yt-dlp_linux_aarch64` |
| `macos-x64` | `macos-x64.zip` | `yt-dlp_macos` |
| `macos-arm64` | `macos-arm64.zip` | `yt-dlp_macos` |

macOS の yt-dlp asset は universal binary を両アーキテクチャで共有する。対象外の組み合わせは preflight 後に即座に失敗させ、HTTP リクエストを送らない。

### 4. runtime は公開済み release の3ファイルで検証する

`project-AI39/takumi-vid-dl` の tag `runtime-v1.0.0` を既定値とし、GitHub REST API で次を取得する。

- `<tag>-<platform>.zip`
- `<tag>-SHA256SUMS`
- `<tag>-manifest.json`

ZIP の SHA-256 とサイズを SHA256SUMS と集約 manifest の両方で照合し、manifest の `tools` と `runtime_manifest_sha256` も検証する。ZIP entry は `runtime/` 配下のみを受け付け、パス走査を拒否する。Unix 実行ファイルは `0755` を付与する。

代替案は ZIP 内の `runtime/manifest.json` だけを信じる方法だった。published manifest との二重照合を外すと、改ざんされた ZIP を検出できないため不採用。

### 5. 更新確認は1日ゲート、state はコンポーネント別に持つ

state は Node.js、FFmpeg、ffprobe、yt-dlp ごとに次の情報を持つ。

```text
components.<name> = {
  installed_version: String,
  last_checked_at: Option<Rfc3339>,
  last_updated_at: Option<Rfc3339>
}
```

判定ルールは次とする。

1. `last_checked_at` から1日未満なら API を呼ばず、state を書き換えない。
2. 1日以上経過して API 要求を行った場合、`last_checked_at` はその時点へ進める。
3. リリース側と同一版ならダウンロードせず、`last_updated_at` を現在時刻へ進める。
4. 新版なら取得・検証・配置が成功したときだけ `last_updated_at` を進める。
5. 取得・検証・配置が失敗したときは `last_updated_at` を据え置く。
6. 更新不要のコンポーネントはファイルも `last_updated_at` も据え置く。

旧 GUI の1時間ゲートは短すぎて GitHub への連続アクセスになりやすいため、既定を1日に変更する。`last_checked_at` は「いつ confirmed したか」、`last_updated_at` は「いつインストールまたは最新確認に成功したか」を表し、責任を分離する。

旧コードから再利用するのは `published_at` の RFC3339 比較、User-Agent 付与、asset 名の完全一致選択である。チェックサム検証、一時ファイル＋原子配置、HTTP エラー検査、上限付きバックオフは新規追加する。

### 6. 進捗画面は Ratatui のコンパクト表示に限定する

`ratatui` と `crossterm` を使う。alternate screen は使わず、端末の末尾数行に段階・状態行・進捗バー・最新ログ1行を描画する。raw mode は bootstrap 中だけ有効にし、RAII guard で必ず復元する。

ダウンロードは `reqwest` の streaming と `tokio` の非同期タスクで行い、チャンク受信ごとに進捗イベントを `mpsc` で UI へ送る。UI はイベント受信と100ms ごとの再描画を行い、ネットワーク待ち中も進捗バーが更新されるようにする。

代替案は `indicatif` などのシンプルなプログレスライブラリだった。ユーザーが Ratatui を指定しているため不採用。`println!` のみの出力は進捗表現が一方向的になり、状態行の更新が困難なため不採用。

### 7. バージョン出力は先頭行だけを抽出する

各ツールを配置先の絶対パスで起動する。Node.js と yt-dlp は出力行をそのまま、FFmpeg と ffprobe は最初の非空行だけを表示する。改行、CR、余分な空白を除去し、失敗時はツール名と終了コードを含む。

### 8. 依存クレートとエラーモデル

追加する依存は `tokio`、`reqwest`、`serde`、`serde_json`、`sha2`、`zip`、`time`、`ratatui`、`crossterm`、`anyhow` を予定する。外部の `gh` CLI には依存しない。エラーは `anyhow::Result` に段階名と対象 asset を付与して伝播させ、UI と終了コードの両方に反映する。

### 9. 機能ごとに関数設計を分割する

各モジュールは1つの関心事だけを持ち、状態は引数で受け取って戻り値で返す。HTTP やファイル操作はトレートまたはクロージャで差し替え可能にし、unit test でネットワークを使わずに判定ロジックを検証する。

| module | 公開関数 | 責務 |
|---|---|---|
| `bootstrap` | `run()`, `emit_stage()` | 段階順序の制御とイベント発行 |
| `platform` | `detect()`, `runtime_asset()`, `ytdlp_asset()` | OS/ARCH 判定と asset 名対応 |
| `preflight` | `check()` | 配置先・権限・state・asset 名の事前確認 |
| `state` | `load()`, `save()`, `needs_check()`, `mark_checked()`, `mark_updated()` | コンポーネント別 state の読み書きと判定 |
| `http` | `fetch_json()`, `download_stream()`, `is_retryable()` | HTTP 共通処理 |
| `verify` | `parse_sha256sums()`, `verify_hash()`, `validate_manifest()` | checksum と manifest 検証 |
| `archive` | `extract_runtime()`, `install_atomic()` | ZIP 展開と原子配置 |
| `runtime` | `ensure()`, `fetch_metadata()`, `compare_components()`, `install_changed()` | runtime の取得・比較・更新 |
| `ytdlp` | `ensure()`, `fetch_latest()`, `select_asset()`, `install()` | yt-dlp の取得・選択・更新 |
| `versions` | `check_all()`, `run_version()`, `first_line()` | version 実行と整形 |
| `ui` | `run()`, `render()`, `TerminalGuard` | Ratatui 描画と端末復元 |

`fetch_metadata()` と `compare_components()`、`needs_check()` と `mark_updated()` を分離することで、「確認する」「比較する」「更新する」「記録する」を独立に test できるようにする。

## Risks / Trade-offs

- [GitHub のレート制限や 403] → 1日ゲート、User-Agent、上限付きバックオフで緩和する。
- [大容量 ZIP の途中失敗] → 一時ディレクトリへ書き込み、検証成功後だけ原子配置する。
- [ZIP 内の不正パス] → `runtime/` 配下以外の entry を拒否する。
- [端末が raw mode のまま残る] → RAII guard で正常・異常の両方で復元する。
- [バージョン出力の形式差] → 最初の非空行を表示し、全文は保持しない。
- [ARM64 の yt-dlp asset 名称変更] → asset 名は設定可能な定数に隔離し、unit test で期待値を固定する。
- [state 時刻の誤更新] → `mark_checked()` と `mark_updated()` を分離し、失敗時は `mark_updated()` を呼ばない。
- [旧テストの失敗] → `tests/hello_world.rs` は新しい既定起動テストへ置き換える。

## Migration Plan

`src/main.rs` の Hello world を bootstrap 起動へ置き換える。`tests/hello_world.rs` を削除または置き換え、プラットフォーム判定・checksum 検証・コンポーネント比較・state 時刻・出力整形の unit test を追加する。初回起動時にのみ全コンポーネントを配置し、以降は1日ごとの確認で更新が必要なコンポーネントだけを置き換える。既存の `<exe-dir>/yt-dlp/` と `<exe-dir>/runtime/` に配置済みのファイルは `<exe-dir>/.takumi-vid-dl/runtime/` へ移動し、state の `last_updated_at` は維持する。ロールバックはコードを前の commit に戻すこととし、配置済みファイルは手動で削除する。
