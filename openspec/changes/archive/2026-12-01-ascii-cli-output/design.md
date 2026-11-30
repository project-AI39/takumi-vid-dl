# Design

## Context

引数あり起動は `app::run` → `run_legacy` → `ui::run` の順で進む。`ui::run` は `stdout().is_terminal()` を見て TTY なら `run_panel`、非 TTY なら `run_plain` を選ぶ。`run_panel` は `render_panel`（Ratatui `Buffer`）を ANSI 24bit 色と罫線へ変換し、`PanelWriter` がカーソルを上へ戻して既存パネルを上書きする。幅は 144 文字固定で、braille スピナーと特殊グリフを含む。

一方 `run_plain` は既に ANSI もカーソル移動もない追記行ループで、段階名と Runtime ラベルは ASCII である。非 ASCII が残るのはダウンロード結果ラベル（`正常` / `問題あり` / `エラー`）と yt-dlp 自身の出力だけ。

詳細な動機と範囲は `proposal.md`、外部契約は `specs/cli-progress-display/spec.md` を参照する。

## Goals / Non-Goals

**Goals:**

- 引数あり起動の TTY 表示を、追記行だけの ASCII 表示へ統一する。
- 旧パネル実装を残したまま、描画ルートだけを停止して戻せる状態に保つ。
- アプリ側の出力から ANSI エスケープ、罫線、特殊グリフ、スピナーを排除する。
- 既存の bootstrap / download 処理、引数渡し、終了コードを変えない。

**Non-Goals:**

- yt-dlp の出力内容の変換（UTF-8 のまま維持し、非 ASCII を置換しない）。
- 引数なし TTY のフル画面 UI の変更。
- 非 TTY の行出力の廃止（TTY と同じルートへ統合するだけ）。
- 依存クレートの削除（ratatui は残置する）。

## Decisions

### 1. 描画ルートだけを停止し、旧実装は残置する

`ui::run` から `stdout().is_terminal()` による分岐を外し、常に追記行ループへ進むようにする。`run_panel`、`PanelWriter`、`render_panel`、`render.rs` は削除せずソースに残す。未参照になる private 項目には `#[allow(dead_code)]` を付けて警告を抑え、既存の `run_panel` / `render_panel` の unit test はそのまま維持する。

- 代替案: 旧コードを削除する — 差分は小さくなるが、表示問題が解消しなかった場合に戻せないため採用しない。
- 代替案: `cfg` で完全にコンパイル除外する — テストからも呼べなくなり、残置の意味が薄れるため採用しない。

### 2. yt-dlp の出力先を TTY でも `PlainLineSink` にする

現在 TTY では `StateLineSink` が yt-dlp の行を `ProgressState.download.logs` へ入れ、パネルが描画している。パネル経由を止めると行が出力されなくなるため、`app.rs` の `DownloadOutput` 選択を TTY の有無にかかわらず `PlainLineSink(stdout(), stderr())` に統一する。出力順は `yt-dlp Command` → `yt-dlp Output` → `Download Status` のまま。`strip_ansi` による ANSI / bare CR の除去は既存動作を維持する。

- 代替案: `StateLineSink` のまま追記行ループから `download.logs` を読む — 状態と出力の二重管理になり、到着順も崩れやすいため採用しない。

### 3. アプリ側の記号を ASCII に統一する

段階の完了行を `[ OK ]  <段階名>`、失敗行を `[ ERROR ]  <段階名>: <理由>` にする。ダウンロード結果ラベル `result_label` を `OK` / `WARN (stderr N lines)` / `ERROR (exit code N)` / `ERROR (no exit code)` に変更する。スピナー、Unicode 罫線、`▎` / `→` / `▰` / `●` / `✓` / `✗` はアプリ側から出さない。

- 代替案: 既存の `ok - ...` 形式を維持する — ASCII ではあるがブラケット付きマーカーの方が結果行と区別しやすいため採用しない。

### 3a. ASCII だけでの可読性向上（実機確認後の追加決定）

実端末で表示は確認できたが、各行が平坦で読みにくいという指摘を受けた。ASCII 文字と記号だけで区切り見出し、ドットリーダーによる整列、`#` / `.` の進捗メーターを追加し、追記行のままモダンな見た目にする。ANSI 色、カーソル移動、再描画は導入しない。

```text
+------------------------------------------------------------+
| TAKUMI VID DL v0.1.0                                       |
+------------------------------------------------------------+
[ OK ]  OS detection
-- runtime ---------------------------------------------------
platform ................. windows-x64
-- status ----------------------------------------------------
READY  [########################] 8/8 stages  6 skipped  4.0s
-- yt-dlp ----------------------------------------------------
Download status: OK
```

- 代替案: ANSI 色やボックス文字で装飾する — 今回の目的（ASCII しか使えない環境でも文字化けを減らす）に反するため採用しない。
- 代替案: 区切り見出しを増やさない — 可読性の指摘に応えるため、この決定を上書きする。

### 4. 行の切り捨てと折り返しを止める

パネル時代の「Output 最大10描画行」「Issues 最大10描画行」はパネル高さに合わせた制限だった。追記行では到着順にすべて出力し、長い行も折り返さず1行として出す。yt-dlp の出力行はそのままとする。

- 代替案: 10行制限を維持する — 情報が欠け、パイプ先のログとも不一致になるため採用しない。

### 5. 既存 spec は delta で置換する

`cli-progress-display` は Ratatui パネル、24bit 色、罫線、braille、日本語ラベルを必須化している。delta spec で関連6要件を MODIFY し、`ダッシュボード風の視覚デザイン` を REMOVE する。新たに `ASCII の表示記号` と `yt-dlp 出力の保持` を ADD する。`tui-wizard` は変更しない。

## Risks / Trade-offs

- **旧パネルのテストが警告や失敗を起きる** → `#[allow(dead_code)]` を付与し、`run_panel` / `render_panel` のテストは維持する。
- **`result_label` の既存テストが日本語を期待している** → ASCII 期待値へ更新する。表示契約の変更なので spec delta と同時に反映する。
- **yt-dlp の日本語出力は UTF-8 のまま残る** → ASCII しか扱えない環境では文字化けし得るが、 yt-dlp の仕様を維持するという今回の前提に沿う。ANSI だけは既存どおり除去する。
- **全行追記によりログ量が増える** → パイプやリダイレクトでも情報が欠けないことを優先する。
- **旧表示への復元が2箇所の差し替えになる** → `ui::run` の分岐と `app.rs` の `DownloadOutput` 選択を戻す手順を Migration Plan に残す。

## Migration Plan

1. `ui::run` を追記行ルートへ統一し、旧ルートに `#[allow(dead_code)]` を付与する。
2. `app.rs` の `DownloadOutput` を常に `PlainLineSink` にする。
3. 段階行と `result_label` を ASCII 化し、対応する unit test を更新する。
4. `README.md` の表示説明を更新する。
5. `cargo fmt --check` / `cargo build` / `cargo test` / `openspec validate --all --strict` を通す。
6. 実端末で引数あり起動を確認する。

戻す場合: `ui::run` の TTY 分岐と `app.rs` の `DownloadOutput` 選択を元に戻せば、残置したパネル描画が有効になる。

## Open Questions

なし。
