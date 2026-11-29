# Design

## Context

動機と範囲は `proposal.md` を参照。確定した事実は次のとおり。

- `src/app.rs:35-37` は bootstrap 完了直後に `drop(tx)` し、`ui_task.await` で UI を終了させている
- `src/app.rs:47` の `DownloadLines` は `writeln!` で端末へ直接書き、ratatui を通していない
- `src/ui/render.rs::render_panel` は `ratatui::Buffer` から ANSI 付き行を組み立てる純粋関数
- `src/ui.rs::PanelWriter::draw` は直前の高さだけカーソルを戻して全行を書き直す。高さが縮むと古い行が残る
- `src/ui.rs::run_panel` はチャネルが閉じるまで描画を続け、最後の変更を反映してから終了する
- `ProgressState::apply` が状態更新の唯一の経路で、`watch::Sender` が `EventSink` を実装している
- yt-dlp の行は長くなり得る。TTY では末尾10行、非 TTY では全行を残す
- 既存 spec は raw mode / alternate screen / `Terminal::clear()` / 全画面描画を禁止し、bootstrap のパーセント表示も禁止している

## Goals / Non-Goals

**Goals:**

- Command / Download / Result を bootstrap と同じ ratatui パネルで描画する
- Download は末尾10行固定エリアとして更新し、見た目と高さを安定させる
- 非 TTY では全行を失わずに出力する
- bootstrap の8段階・Summary・端末モード契約を壊さない

**Non-Goals:**

- raw mode / alternate screen / 全画面クリアの導入
- キー操作によるスクロール
- yt-dlp 出力のパース（進捗バー・速度・ETA の独自描画）
- 認証情報マスクと終了コード契約の変更
- `-U` / `--update-to` など既知の既存項目への手入れ

## Decisions

### 1. UI task をダウンロード完了まで生存させる

`app.rs` は `drop(tx)` を download の Result 表示後まで遅らせる。bootstrap と download の両方を同じ watch チャネルへ流す。

- 代替案: bootstrap の下に別の ratatui カードを置く → カードが2つになり見た目が統一されない。却下
- 代替案: 現在の `DownloadLines` のまま見出しだけ整形 → ratatui 描画にならない。却下
- `ProgressState.finished` は bootstrap 完了の意味で残し、download は別フィールドで表現する。`run_panel` はチャネル close で終了するため、`finished` が true でも描画は続く

### 2. 状態を `ProgressState.download` に集約する

`DownloadDisplay` に次を持たせる。

```text
command_lines: Vec<String>   // 折り返し済み・全文
logs: VecDeque<String>       // Download 表示用。常に10要素（空行パディング）
issues: VecDeque<DownloadIssue> // 警告/エラー用。最大10描画行
stderr_lines: usize
result: Option<String>
```

`DownloadIssue` は `{ text: String, level: Warning | Error }` とする。`ProgressEvent` に `DownloadStarted { command_lines }` / `DownloadLine { text, stderr }` / `DownloadIssue { text, level }` / `DownloadFinished { label }` を追加し、`ProgressState::apply` で反映する。状態更新の唯一の経路という既存パターンを維持する。

- 代替案: `app.rs` から直接 `send_modify` する → 更新経路が2つになり 6561 パターンの検証手法が壊れる。却下

### 3. 最大10行までの成長と行数管理

`logs` は空で開始し、行が届くたびに `push_back` する。10行を超えたら `pop_front` して古い描画行から捨てる。描画は実際にある行だけ行う。

- 代替案: 先頭から10個の空文字で初期化して高さを固定 → 序盤に空行が多く見づらい。却下
- yt-dlp の行は `wrap_text` で表示幅 140 に折り返し、複数描画行に分割する。末尾バッファは「描画行」を最大10個保持する
- これにより長い行も全文が見え、高さは行の増加に応じて10行まで伸び、以降は一定になる
- Command も同じ折り返しを使い、全文を残す（切り詰めない）

### 4. `LineSink` の実装をモードで分ける

TTY 用の sink は ANSI と bare CR を落とし、表示幅で折り返した**描画行ごと**に `DownloadLine` イベントを発行する。stderr の行は `ERROR:` で始まるかどうかで `Error` / `Warning` を判定し、同じ描画行を `DownloadIssue` としても発行する。stderr の行数は折り返す前の元の行で1回だけ数える。非 TTY 用の sink は従来どおり元の行を直接 stdout / stderr へ書き、全行を残す。

- 代替案: 全行を状態にも保持して非 TTY で出力 → メモリ保持が復活し、今回の「TTY は末尾10行」の狙いと矛盾する。却下
- 非 TTY の `run_plain` は Command と Result を状態から出力し、Download 行は sink が直接書くため二重出力しない
- stderr の行数は両モードで数え、Result 判定に使う

### 5. 描画は `render_panel` に統合する

`render_panel` は bootstrap の `Progress` / `Result` / `Summary` を描画した後、`download` があれば `Command` / `Download` / `Download Result` を続けて描画する。`Download Result` には蓄積した警告／エラー行を古い順に最大10描画行並べ、`Error` は赤、`Warning` は黄で描画し、その下に状態マーク付きの最終ラベルを緑／黄／赤で置く。マークは `正常` が `●`、`問題あり` が `●`、`エラー` が `✗` とし、色はラベルと同じにする。

- カーソル移動は既存の `PanelWriter` の「前回高さだけ上へ戻す」方式のみ
- 高さは Command 追加時に増え、Download 中は一定。`Download Result` は issue 行が増えるたびに最大10行まで伸び、最後のラベルで1行増える。縮むことはない
- ログ行は空行でパディングせず、実際にある行だけを描画する。10行に達するまでは高さが伸び、以降は一定
- issue 行も max10 で切り詰めるが、最後のラベルだけは必ず表示する
- パネル幅を 144 文字（本文幅 140）へ広げる。幅は定数1箇所で管理し、bootstrap / Command / Download / Result で同じ値を使う

### 6. 既存契約を維持する

- bootstrap の `Stage::ALL`（8段階）と `Summary` の分母は変更しない
- raw mode / alternate screen / `Terminal::clear()` / 全画面描画は使わない
- 認証情報のマスク範囲、`WARNING` のみで exit 0 なら CLI も 0 という契約は変更しない
- spec は `video-download` の出力契約と `cli-progress-display` の3 requirement を更新するだけ

## Risks / Trade-offs

- [行到着ごとの状態更新が多くなる] → `watch` は最新状態だけを保持し、`run_panel` は 120ms の tick も持つ。再描画は高頻度だが行数は一定
- [長い行が複数の描画行を占める] → 末尾10描画行のバッファなので、直近に遡れる元の行数は減る。全文は折り返しで表示される
- [Command が折り返して高くなる] → 全文表示を優先した。高さは Command 確定後に固定される
- [イベント追加で既存テストの expected shape が変わる] → bootstrap のみのケースでは download イベントを発行しないため、既存 6561 パターンは不変
- [UI task の生存が延びる] → download が完了しないとチャネルが閉じない。fail-fast と cleanup は既存の phase runner が担う
- [`ERROR:` prefix 判定が yt-dlp の書式変更に弱い] → 判定が外れても Yellow の Warning として残り、行自体は失わない
- [警告が多くて Result が伸びる] → 最大10描画行で打ち切り、最後のラベルは常に残す

## Migration Plan

1. S1: `ProgressState` / `ProgressEvent` を拡張し、TTY 用 sink と `render_panel` を更新する。unit テストを追加。ゲート: fmt / build / test / validate
2. S2: `app.rs` の結線と非 TTY 分岐、README を更新し、TTY / 非 TTY / 実ダウンロードを確認する。ゲート: 10行固定、全行出力、プロンプト保持

各 step は1 commit とし、ゲート失敗時はその commit を revert する。実ダウンロードの受入はユーザー確認に委ねる。

## Open Questions

なし。
