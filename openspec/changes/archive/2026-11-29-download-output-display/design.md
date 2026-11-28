# Design

## Context

動機と範囲は `proposal.md` を参照。決定済みの事実は次のとおり。

- `src/app.rs` は bootstrap のパネルを `drop(tx); ui_task.await` で確定させてから download を実行する。download の ProgressEvent は `NoopSink` で破棄される
- `src/ui.rs:15-22` の `TerminalLines` が yt-dlp の行を `println!` / `eprintln!` で素のまま出す
- `src/core/output.rs` の `LineSink` は `(&str, stderr: bool)` だけを運ぶ
- `src/infra/process.rs` は `\r` / `\n` で行分割し、`--encoding utf-8` の既定化により出力は UTF-8 として届く
- 実測: stdout に `[youtube]` / `[download]` / `[Merger]` の通常・進捗行、stderr に `ERROR:` / `WARNING:` が出る
- yt-dlp は verbose 出力で `-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` と `-u=VALUE` / `-p=VALUE` の値を `PRIVATE` にする。`--headers` / `--add-headers` / `--client-certificate-password` と、短縮連結形 `-pSECRET` はマスクしない
- シェルが入力時にエコーした内容は、私たちのプロセスが始まる前に既に端末に出ており隠せない
- 引数は `std::env::args_os()` で `OsString` として保持されているため、シェル文字列の再パースは不要

## Goals / Non-Goals

**Goals:**

- bootstrap のモダンな意匠を引き継ぐ Command / Download / Result を Summary の後ろに追加する
- yt-dlp の出力仕様に依存せず、行をそのまま書き足す
- 実際に実行されたコマンドを、認証情報だけ隠して全文見せる
- 警告は表示するが、yt-dlp の終了判定を尊重する

**Non-Goals:**

- yt-dlp の行をパースして進捗バー・速度・ETA を独自描画する
- 全ログをメモリに保持する、対話スクロールを実装する
- raw mode / alternate screen / 全画面クリア
- bootstrap の8段階集合、`render_panel`、`Summary`、argv の入力契約の変更
- `-U` / `--update-to` など既知の既存項目への手入れ

## Decisions

### 1. 再描画ではなく書き足しにする

bootstrap パネルを確定させた後、Command / Download / Result を下へ追記するだけにする。

- 代替案: 直近 N 行をバッファしてパネルを再描画 → ログ保持とカーソル移動が必要で、`PanelWriter` の高さ管理と非 TTY 分岐が複雑になる。却下
- 代替案: キー操作でスクロール → raw mode と端末復元が必要で、既存の「端末モードを変更しない」契約に反する。却下
- 書き足しならログは全て端末のスクロールバックに残り、実装は `println!` / `eprintln!` の延長で安定する

### 2. yt-dlp の出力は解析しない

`LineSink` の `stderr: bool` だけで問題の有無を数え、終了判定は yt-dlp の exit code に任せる。

- `ERROR:` / `WARNING:` の prefix 判定は色付けにも使わない。 yt-dlp が書式を変えても表示は壊れない
- stderr に情報行的な行が混じっても「問題あり」と数える保守的な扱いにする
- WARNING のみで exit 0 なら CLI も 0。yt-dlp の規約から逸脱しない

### 3. Command は実行用 argv のクローンから作る

`video::ytdlp_argv` が確定させた argv と yt-dlp の実行ファイルパスから表示用文字列を作る。推測や再構築はしない。

- 表示用 `Vec<OsString>` をクローンし、最初の `--` までを走査して次を `PRIVATE` に置き換える
- 対象: `-u` / `-p` / `--username` / `--password` / `--video-password` / `--ap-username` / `--ap-password` と、それぞれの `=` 付き形式、短縮連結形 `-uVALUE` / `-u=VALUE` / `-pVALUE` / `-p=VALUE`
- フラグ名と並びは維持し、値だけを ASCII の `PRIVATE` にする。`--headers` / `--add-headers` / `--client-certificate-password` は yt-dlp に合わせて全文残す
- マスクは `to_string_lossy()` より前に行うため、Windows の不正サロゲートや Unix の不正バイトでも漏れない
- 実行用 argv は一切変更しない。認証は従来どおり動く
- 全文を折り返して表示し、長い引数も切り詰めない

### 4. ANSI と bare CR を落とす

yt-dlp 由来の ESC シーケンスを best-effort で除去し、`\r` / `\n` の行分割は既存のまま使う。

- 実測では `--color always` でも ESC 0 件だったが、契約として保証する
- 最後の行は必ず改行で終わらせ、シェルプロンプトと連結しない

### 5. 非 TTY は行出力を維持する

パネルを出さず、Command / Download / Result を通常行として順に出す。ANSI と bare CR は含めない。

### 6. 既存契約を壊さない

bootstrap の段階集合・Summary・色・スピナー・非 TTY の段階行は変更しない。変更する spec は `video-download` の出力契約と `cli-progress-display` の追加 requirement だけである。

## Risks / Trade-offs

- [シェルが入力時にエコーした秘密は隠せない] → 私たちが追加する表示での露出だけを防ぐ。README に注意を記載する
- [`--headers` / Cookie は全文表示になる] → yt-dlp 自身も出す範囲なので合わせる。必要なら別 change で拡張する
- [yt-dlp が新しい private オプションを追加する] → マスク一覧は保守対象。既知のものだけを対象とする
- [Command が非常に長くなる] → 折り返して全文表示するので情報は失わないが、端末の行数は増える
- [stderr に情報行が混じると「問題あり」になる] → 保守的な誤検知として受け入れる
- [スクロールがない] → 古い行はパネルから消えず、端末のスクロールバックで確認する
- [全角スペースなどの非 ASCII 空白はシェルの区切りにならない] → argv トークン内に残り yt-dlp が `no such option` を返す。CLI で正規化せず、そのまま渡して yt-dlp のエラーとして報告する。半角スペースの複数はシェルが分解するため argv は通常形と同じ

## Migration Plan

1. S1: 表示用 argv のマスクと Command セクション、書き足し用 sink を実装し、unit テストを追加する。ゲート: fmt / build / test / validate
2. S2: Result セクションと app の結線、README を更新し、非 TTY / TTY / 実ダウンロードを確認する。ゲート: ANSI・bare CR なし、全文 Command、マスク、Result 表示

各 step は1 commit とし、ゲート失敗時はその commit を revert する。実ダウンロードの受入はユーザー確認に委ねる。

## Open Questions

なし。
