# Design

## Context

動機は `proposal.md` を参照。前提は `event-driven-progress` の S5.5 が PASS 済みであること。unit は 76 / integration 2 を基準とし、出力比較は S5.5 の platform / runtime directory 行を使う（バージョン行はネットワーク依存のため比較対象外）。`bootstrap::run()` が workspace・状態読込・チャネル生成・UI task の起動・worker の join をすべて行い、実処理は `bootstrap.rs` の `impl Stage::execute` に置かれている。このままダウンロード処理を足すと、UI の寿命とフェーズ順を誰が持つかが曖昧になり、`main` と `bootstrap` が神関数化する。前 change で進捗はイベント列と `apply` による単一書き込み口に統一され、イベント型には `Phase` が含まれていることを前提とする。

## Goals / Non-Goals

**Goals:**

- fail-fast・未実行段階の halt・公開順を全フェーズ共通の実行エンジンに集約する
- UI task とイベントチャネルの所有を app 層へ移す
- 入力解析とダウンロードの境界を型として用意する
- 引数なし起動の挙動を完全に維持する

**Non-Goals:**

- URL と yt-dlp 引数の解釈（入力形式の決定は次の change）
- yt-dlp プロセスの起動と出力ストリーミング
- spec の変更（挙動が不変のため）
- ダウンロード進捗の表示デザイン

## Decisions

### 1. `run_stage` を `run_phase<P: PhaseRunner>` へ汎化する

`PhaseRunner` は関連型 `Step` / `Context` と `async fn run` を持つ。`run_phase` が全 step について開始・確定を発行し、失敗時は後続を halt として確定して打ち切る。bootstrap と download は同じエンジンを共有する。

代替案 A: `enum Step` と両フェーズを抱える `AppContext` を導入する。却下。13字段の god context が復活するため。
代替案 B: トレイトオブジェクト。却下。関連型を使うことでフェーズごとの型安全を保てるため。

rustc 1.100 のため trait 内の `async fn` は利用可能である。

### 2. app がイベントチャネルと UI task を所有する

`app::run()` が `watch` チャネルを作成し、UI task を spawn し、bootstrap phase を実行し、必要なら download phase を実行し、sender を落として UI task を join する。`bootstrap` は UI を起動せず、与えられた sink へイベントを出すだけになる。

代替案: bootstrap が UI を起動したまま、app が第二フェーズを追加する。却下。第一フェーズの完了時に UI が終了するか、寿命の管理が2箇所に分かれるため。

### 3. `cli.rs` は境界のみを用意し、入力の解釈はまだ行わない

`Args` 型と no-arg の検証だけを置く。URL / yt-dlp 引数の形式はダウンロード実装の change で決定する。今ここで形式を決めると、未実装の契約を spec に載せることになる。

代替案: `cli.rs` を後回しにする。却下。後で `main` に解析を追加する際にまた境界を移動するため。

### 4. `download.rs` は `PhaseRunner` を実装する骨格だけを持つ

`DownloadRequest` / `DownloadStep` / `DownloadContext` を定義し、`PhaseRunner` を実装する。`DownloadStep` は当面 `Prepare` の1要素とし、`run` は URL 未設定を理由に `Outcome::Skipped` を返す。段階参照は `StepRef::Download` を使い、bootstrap の `Stage` をダミー流用しない。app は `Args::has_url()` が真のときだけ download phase を `run_phase` で実行する。URL はまだ入力できないため、既存の引数なし起動では何も起きない。プロセス起動・argv 構築・出力解析は含まない。S6.5 では `impl PhaseRunner` が bootstrap の1つ、S7.5 で2つになることを確認する。

代替案: download モジュールを作らない。却下。`run_phase` の汎化が本当に複数フェーズで動くことを型レベルで確認できなくなるため。

### 5. 結合テストを app 境界へ更新する

`tests/bootstrap.rs` は `main.rs` の文字列を検査している。S6 で `main` が `app::run()` を呼ぶため、文字列検査と `bootstrap::run` の参照を更新する。

## Risks / Trade-offs

- [trait の関連型と async の組み合わせでコンパイルが通らない] → rustc 1.100 で対応可能。Gate S6.5 の `cargo build` で確認
- [結合テストが壊れたまま見逃される] → Gate S6.5 で `tests/bootstrap.rs` の更新を明示的に確認
- [UI 所有権の移動で表示が壊れる] → Gate S6.5 で実 TTY を S5.5 と比較
- [download 骨格が dead code になる] → 許容。次 change で実装する型の置き場所として機能する

## Migration Plan

1. `S6` `run_phase` 汎化・`app.rs` / `cli.rs` 新設・`main` 更新 → `S6.5` 検証ゲート
2. `S7` `download.rs` 骨格追加 → `S7.5` 最終受入ゲート

各 step は1 commit。ゲート失敗時はその commit を revert する。具体的な確認内容は `tasks.md` を参照。

## Open Questions

- URL と yt-dlp 引数の入力形式（URL の後に `--` で区切った argv 列を推奨）は、ダウンロードを実装する次の change で決定する。この change の設計とタスク分割には影響しない。
