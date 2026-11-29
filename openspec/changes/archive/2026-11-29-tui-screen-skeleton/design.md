# Design

## Context

動機と範囲は `proposal.md` を参照。確定した事実は次のとおり。

- `src/app.rs` は `cli::Args::parse()` の後、常に `startup::run()` を実行し、引数がある場合だけ download へ進む
- 現在の UI は ratatui の `Buffer` を ANSI 文字列へ変換し、`PanelWriter` がカーソルを上移動して上書きする方式で、raw mode / alternate screen は使わない
- 過去の `2026-11-28-simplify-cli-progress-display` で、通常画面へ直接全画面描画したことがシェルプロンプト上書きの原因になり、Terminal / crossterm を削除した経緯がある
- `ratatui 0.29` と `crossterm 0.28` は既に依存解決済み（`Cargo.lock`）で、`crossterm` を直接 dependency に追加すれば API を参照できる
- 引数なし TTY で bootstrap を実行する契約は `cli-foundation` にあり、今回も維持する

## Goals / Non-Goals

**Goals:**

- 引数なし TTY で安全に全画面 UI を起動し、終了時に必ずプロンプトへ戻す
- 6つの仮画面を定義順に表示し、キーとマウスで遷移できる骨格を作る
- 既存の pass-through 実行と非 TTY 行出力を一切変更しない
- 将来の設定画面・実行画面を同じルーターへ載せられる構造にする

**Non-Goals:**

- オプション一覧の取得、`--help` のパース、argv の組み立て
- 出力ディレクトリ／URLs の実入力と設定値の保持
- yt-dlp の実行とキャンセル
- 既存の `core::progress` / `startup` / `video` のロジック変更

## Decisions

### 1. モードは入口で分岐する

`app::run()` の先頭で次を判定する。

```text
argv なし && stdout.is_terminal()  -> フル画面 TUI
それ以外                            -> 既存ルート
```

引数ありを常に既存ルートにすることで、`takumi-vid-dl <yt-dlp argv...>` が `yt-dlp <argv...>` と等しいという契約を維持する。代替案の「常に TUI を起動して引数を入力欄へ入れる」は、スクリプト利用と pass-through 契約を壊すため却下。

### 2. 既存の `PanelWriter` は拡張しない

フル画面 UI は `ratatui::Terminal<CrosstermBackend<Stdout>>` に直接 widget を描画する。`AlternateScreen` / `RawTerminal` / `EnableMouseCapture` を重ね、RAII guard の `Drop` で逆順に解除する。

- 代替案: 既存の ANSI + カーソル上書きを拡張して擬似画面遷移を作る → キー入力の読み取りが不定で、過去のプロンプト上書き問題も再発しやすいため却下
- alternate screen を使うことで、終了時に元の画面内容が復元され、実行開始行とシェルプロンプトが自然に保たれる

### 3. 画面は enum と純粋な遷移関数で表す

```text
Screen::{ Logo, Result, Options, OutputDirectory, Urls, Run }
Nav::{ Next, Back, Quit, Stay }
fn navigate(screen, Nav) -> Screen | Quit
```

キーイベントとマウスクリックは同じ `Nav` に正規化してから `navigate` へ渡す。これにより `TestBackend` を使わずに遷移ロジックを unit test でき、実端末に依存しない。画面の描画は `render(screen, frame) -> Vec<Line>` のような純粋関数にする。

### 4. bootstrap は Logo 画面の裏で走らせる

`startup::run()` を UI ループと並行する task として起動し、`Logo` 画面に段階メーターとスピナーを表示する。bootstrap 完了イベントを受け取ったら `Result` 画面へ自動遷移する。

- 代替案: bootstrap 完了後に TUI を起動する → logo が何もしない待ち画面になり、フリーズと誤解されるため却下
- 既存の `ProgressState` / `ProgressEvent` は流用し、仮画面では段階名と完了数だけを使う。バイト進捗とパーセントは既 spec どおり表示しない

### 5. spec の禁止条項は経路で分ける

`cli-progress-display` の「全画面描画・raw mode・alternate screen 禁止」は compact panel 経路（引数あり TTY／非 TTY）に限定し、引数なし TTY は `tui-wizard` が管轄する。両 capability の境界を spec 本文に明記し、解釈が割れないようにする。

## Risks / Trade-offs

- [過去のプロンプト上書きが再発する] → alternate screen + RAII guard で復元を保証し、実端末で正常／エラー／Ctrl-C の3経路を確認する
- [stdin が端末でないのに stdout が端末の場合、キー入力が取れない] → 実装では stdin と stdout の両方を確認し、片方でも無効なら既存ルートへフォールバックする
- [SIGKILL や電源断では `Drop` が走らない] → 通常の終了経路のみを保証対象とし、プロセス強制終了は想定外とする
- [Windows の旧ターミナルで mouse capture が効かない] → キー操作を常に有効にし、マウスは補助手段として扱う
- [仮画面のまま bootstrap が失敗する] → 端末を復元してから非ゼロ終了し、エラーは `cli-foundation` の契約どおり表示する

## Migration Plan

1. S1: `crossterm` 直接依存と入口分岐を追加し、引数あり／非 TTY が不変であることを確認する
2. S2: TUI ルーター、6つの仮画面、キー／マウス操作を追加する
3. S3: bootstrap の並走と Logo のローディング演出を接続する
4. S4: 端末復元の3経路を実端末で確認し、spec を sync して archive する

ロールバックはこの change の commit を revert する。既存ルートは分離されているため、フル画面 UI 側だけを切り離せる。

## Open Questions

- Windows Terminal / PowerShell / cmd のそれぞれで mouse capture の挙動に差があるかは、実装後の実機確認で詰める（spec とタスク分割には影響しない）
