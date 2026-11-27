# Design

## Context

UI と bootstrap が1つの async task 内で `select!` を回しており、同期処理の間に ticker がポールされない。段階ラベルは producer と UI で文字列として重複管理され、未表示の段階が集計だけに残る。動機と範囲は `proposal.md`、外部契約は spec delta を参照する。

## Goals / Non-Goals

**Goals:**

- 描画を bootstrap 処理から完全に分離し、同期処理中もスピナーを止めない。
- 段階集合と skip 判定を1箇所に集約し、実行・表示・集計のずれを構造的に消す。
- 完了状態とエラーを状態として公開し、UI の終了条件を明確にする。
- ダウンロードを一時ファイルへストリーミングし、ハッシュを取得中に計算する。
- 既存の視覚デザインと非 TTY 出力を維持する。

**Non-Goals:**

- パネルの見た目、色、幅、記号の変更（段階行が1行増えること除外）。
- ダウンロード元・検証ロジック・state の日次ゲートそのものの変更。
- キー入力によるキャンセル、対話機能、フルスクリーン TUI。
- 新しい外部 crate の追加。

## Decisions

### 1. 段階集合を enum の定数配列で定義する

`src/progress.rs` に `Stage`、`StageStatus`、`Outcome`、`ProgressState` を置く。`Stage::ALL` が実行順と表示順の唯一の情報源になる。

```text
Stage::ALL = [OsDetection, RuntimeDownload, RuntimeChecksum,
              RuntimeExtract, RuntimeInstall, YtdlpDownload,
              YtdlpInstall, VersionCheck]
```

各段階は `label()` と `execute(plan, ctx) -> Result<Outcome>` を持ち、`Outcome::Done` / `Outcome::Skipped` を返す。文字列ラベルを event で受け渡す方式を廃止し、表示行と集計の分母を `Stage::ALL` から導く。

代替案は `Plan` イベントで段階一覧を送る方法だった。実行リストと表示リストが別のままになるため、`yt-dlp install` のような漏れが再発しうるので不採用。

### 2. skip 判定は `BootstrapPlan` に集約する

現在の skip 判定はグループ単位で、段階ごとに再計算すると矛盾する。

```text
bad:  RuntimeDownload が mark_checked -> RuntimeChecksum が needs_check=false で skip
```

orchestrator が起動時に一度だけ判定し、結果を `BootstrapPlan` として保持する。

```text
BootstrapPlan (不変)
  runtime_needed: bool          <- state::needs_check の結果
  ytdlp_needed: bool            <- state::needs_check の結果
```

`ytdlp_current` は最新 tag を取得した後にしか判定できないため plan には入れず、`BootstrapContext.ytdlp_current` が実行中に設定する。

各段階は判定を再計算せず plan を読むだけにする。`BootstrapPlan` は起動時に計算した不変の判定のみを持ち、`state::mark_checked` / `state::save` も実行中の作業データも持たない。

実行中に変化するデータは `BootstrapContext` が受け持つ。

```text
BootstrapContext (可変)
  state: State
  preflight: Preflight
  client: reqwest::Client
  runtime_archive: Option<TempArtifact>       // path + sha256
  runtime_manifest: Option<AggregateManifest>
  changed: HashSet<Component>
  ytdlp_artifact: Option<TempArtifact>
  versions: Option<Vec<VersionLine>>
```

段階をまたぐ受け渡しはすべて ctx 経由にする。グローバル状態や ad-hoc な `Option` を増やさない。

```text
RuntimeDownload.execute  -> 一時 path + hash + manifest を ctx へ / mark_checked + save
RuntimeChecksum.execute  -> ctx.changed を設定（plan は変更しない）
RuntimeExtract.execute   -> ctx.runtime_archive を読む
RuntimeInstall.execute   -> ctx.changed を読む / mark_updated + save
YtdlpDownload.execute    -> ctx.ytdlp_artifact を設定 / mark_checked + save
YtdlpInstall.execute     -> ctx.ytdlp_artifact を読む / mark_updated + save
VersionCheck.execute     -> ctx.versions を設定
orchestrator             -> ctx.versions から ResultData を組み立てる
```

代替案は各段階が自分で `needs_check` を見る方法だった。上記の矛盾が起きるため不採用。

### 3. `tokio::sync::watch` で状態を共有する

```text
+-------------------------------------------------------------+
| ProgressState                                               |
|   stages: [(Stage, StageStatus)]   (Stage::ALL 順)           |
|   result: Option<ResultData>                                 |
|   error: Option<String>                                      |
|   finished: bool                                             |
+-------------------------------------------------------------+
       ^ write                                 | read
       |                                       v
+---------------------------+      +---------------------------+
| orchestrator task         |      | UI task                   |
|  run_stage x N            |      |  changed / ticker         |
+---------------------------+      +---------------------------+
```

`ResultData` は platform、runtime directory、Node.js / FFmpeg / ffprobe / yt-dlp の行、経過時間を持ち、orchestrator が計算して状態に設定する。UI は結果を組み立てず、状態を描画するだけにする。

`mpsc<Event>` ではなく `watch` を選ぶ。UI に必要なのは履歴ではなく最新状態だけなので、`event -> Snapshot` の変換を消せる。更新が短時間に連続しても最新値だけ描画すればよい。

### 4. 順序は orchestrator、描画は UI に分離する

```text
main: watch::channel -> drop(original tx) -> spawn(ui) -> spawn(orchestrator) -> join

orchestrator:
  plan = BootstrapPlan::compute(&state)
  for stage in Stage::ALL {
      state.set(stage, Running)
      match stage.execute(&plan, ctx).await {
          Ok(Done)    => state.set(stage, Success)
          Ok(Skipped) => state.set(stage, Skipped)
          Err(e)      => { state.set(stage, Failed(e)); break }
      }
  }
  state.finish(result_or_error)
```

- `main` は元の `watch::Sender` を明示的に drop する。残すと orchestrator 終了後も channel が閉じず、UI が `changed()` 待ちで残る。
- UI を orchestrator より先に spawn する。逆順だと先頭段階が `Running` になった後に UI の初期描画が走り、起動直後に全部 pending という想定が崩れる。
- UI はループに入る前に pending 状態のパネルを1回描画する。
- UI は bootstrap future を待たず、`rx.changed()` とローカル ticker だけを `select!` する。

代替案は UI が各段階を順番に await する方式だった。UI と work がまた同じ task に戻り、同期処理でスピナーが止まるため不採用。

### 5. 同期処理の境界とダウンロードのストリーミング

ZIP バイト列を `Vec<u8>` に溜め込む方式をやめ、一時ファイルへ直接ストリーミングする。

```text
HTTP response --tokio::io::copy--> temp file
                    |
                    +-- ストリーム中に SHA-256 を更新
                    |
             spawn_blocking: temp file から ZIP 展開
                    |
             spawn_blocking: 配置 (fs::copy)
```

| 処理 | 境界 |
|---|---|
| ZIP / yt-dlp のダウンロード | `tokio::io::copy` による非同期書き込み（自然に yield） |
| ZIP の SHA-256 | ダウンロード中に1回だけ計算 |
| ZIP 展開 | `spawn_blocking`（入力は一時ファイルの path） |
| 配置 (`fs::copy`) | `spawn_blocking` |
| バージョン確認 | `tokio::process::Command` |
| state 保存 | 同期のまま（軽量） |

取得 API は用途で2つに分ける。

```text
download_bytes()   : SHA2-256SUMS / aggregate manifest のような小さなテキスト。
                     Vec<u8> を返し、既存の呼び出しを維持する。
download_to_file() : runtime ZIP / yt-dlp binary のような大きなバイナリ。
                     一時ファイルの path と計算済み SHA-256 を返す。
```

`download_stream()` は廃止し、7箇所の呼び出しをこの2つへ振り分ける。

`archive::extract_runtime` は `&[u8]` ではなく一時ファイルの path を受け取るように変更する。一時ファイルは `preflight::temp_root` に置き、完了時・エラー時に必ず削除する。

代替案は `Arc<Vec<u8>>` を `spawn_blocking` 間で共有する方法だった。約150MB のメモリを保持し、明示的な `yield_now()` が必要で、ハッシュも別パスで再計算になるため不採用。

### 6. 描画を純粋関数にする

`render_panel(&ProgressState, frame) -> Vec<String>` を端末・tokio 非依存の純粋関数にする。`PanelWriter` はパネル内の ANSI カーソル移動だけを担当する。UI task はこの2つを繋ぐだけにし、テストは `ProgressState` を渡すだけで描画を検証できる。

### 7. 完了とエラー（fail-fast を維持した堅実化）

orchestrator は成功時も失敗時も必ず `result` / `error` と `finished` を **同じ状態更新で** 設定する。UI は `finished` を見て最終パネルを1回描画し終了する。channel close は補助的な終了条件として扱う。

失敗時も fail-fast を維持する。段階が `Err` を返したら `run_stage()` が `Failed` を設定し、`orchestrate()` の `?` でループを抜ける。後続段階は実行しない。

失敗時の後始末を3点追加する。

1. **未実行段階の確定**: 失敗時にまだ `Pending` の段階を `StageStatus::Aborted` に変換する。表示は `–` / `halt` とし、`skip` と混同しない。完了段階数（`Success + Skipped`）には算入しない。
2. **部分 Result の公開**: `finish_error()` はエラー理由に加え、その時点で得られている `ResultData` も保持する。platform と runtime directory は常に、version 行は `VersionCheck` が完了していれば表示する。
3. **一時成果物の削除**: 一時 ZIP / yt-dlp / 展開ディレクトリは成功・失敗のどちらでも削除する。`cleanup()` をループ後の成功パスだけではなく、orchestrator の全終了パスで呼ぶ。

```text
orchestrate:
  let outcome = async {
      for stage in Stage::ALL { run_stage(...).await?; }
      Ok(result_lines(&ctx))
  }.await;
  let cleanup_result = cleanup(&ctx).await;   // success/error の両方で実行
  publish(outcome, cleanup_result)            // finished を同じ更新で出す
  outcome
```

`Aborted` は失敗した段階より後ろの段階だけに適用し、既に成功・スキップ済みの段階は維持する。非 TTY では `Aborted` の行は出力しない。

### 8. 非 TTY の契約

非 TTY でも UI task は状態を監視するが、Ratatui buffer と ANSI は作らない。

```text
state が Success へ遷移 -> `ok - <label>` を1行出力
state が Failed へ遷移  -> `error - <label>: <reason>` を1行出力
finished               -> ResultData の各行を改行付きで出力して終了
```

段階の `Skipped` は行を出さない。これは現在の非 TTY 出力（完了行＋最終行）と同じ見え方になる。

`watch` は最新状態だけを渡すため、短い段階では `Success` と `finished` が同じ更新に畳まれる。UI は「出力済みの段階数」を追跡し、状態更新ごとに `Stage::ALL` を走査して未出力の完了行／失敗行をすべて出す。最後に `finished` を見て結果行を出力する。

### 9. モジュール構成

```text
src/progress.rs   Stage / StageStatus / Outcome / ProgressState / BootstrapPlan / BootstrapContext
src/ui.rs          render_panel / PanelWriter / run (描画専任)
src/bootstrap.rs   plan 計算 + orchestrator + wiring
src/runtime.rs     段階実装（spawn_blocking 境界）
src/ytdlp.rs       段階実装
src/http.rs        一時ファイルへのストリーミング
src/archive.rs     path 入力の展開・配置
src/versions.rs    tokio::process 化
```

`ui.rs` の約980行を状態保持・描画・Writer・ループに分割し、責任ごとのファイル境界を作る。

### 10. テスト

- `Stage::ALL` の件数と Summary の分母が一致すること。
- `BootstrapPlan` の skip 判定が1回だけ計算され、後続段階が再利用すること。
- 段階間データが `BootstrapContext` 経由で受け渡され、plan が不変のままであること。
- 段階ごとに状態遷移が1回だけ起きること。
- 同期処理を模した future が止まっている間も UI が ticker を進めること。
- 一時ファイルが成功・失敗の両方で削除されること。
- `download_bytes()` と `download_to_file()` がそれぞれ小さなテキストと大きなバイナリに使われること。
- エラー時に `finished` と理由が状態に残り、UI が終了すること。
- 失敗時に後続段階が `Aborted` となり、完了段階数に算入されないこと。
- 失敗時も取得済みの Result 行が表示され、一時成果物が残らないこと。
- 非 TTY で状態更新が畳まれても全段階の完了行が欠けず、ANSI と bare CR が出ないこと。

## Risks / Trade-offs

- [watch が更新を畳む] → 最終状態だけ描画すればよいため問題ない。中間フレームはスピナーで表現する。
- [`Stage` enum と実装の対応が増える] → `execute()` を enum に集約し、追加時は1箇所だけを変更する。
- [一時ファイル方式で `archive` API が変わる] → 呼び出し元を `Stage::execute` に集約し、影響範囲を限定する。
- [一時ファイルの残置] → orchestrator の全終了パスで削除し、テストで確認する。
- [未実行段階の誤解] → `wait` / `skip` ではなく `halt` で表示し、完了段階数に算入しない。
- [既存の TTY 表示が変わる] → 描画関数と色・記号・幅は変更せず、状態の流れだけを差し替える。
- [end-to-end 検証が難しい] → 実 TTY でダウンロード中のスピナー継続を確認する。

## Migration Plan

1. `src/progress.rs` を追加し、`Stage` / `StageStatus` / `Outcome` / `ProgressState` / `ResultData` / `BootstrapPlan` / `BootstrapContext` を定義する。
2. `ui.rs` を状態描画へ切り替え、イベント適用ロジックを削除する。
3. `bootstrap.rs` を plan 計算 + orchestrator + wiring へ変更し、task を spawn する。
4. 各段階を `Stage::execute` へ移し、`http` / `archive` を一時ファイル方式へ、`versions` を async process へ移行する。
5. `cargo test` と実 TTY でスピナー継続・カウント整合・プロンプト保持を確認する。
6. 問題が出た場合は `git checkout` で直前 commit に戻す。

## Open Questions

なし。
