# Proposal

## Why

引数なし起動は現在 bootstrap だけを実行して終了する。対話的にダウンロード設定を組み立てたい場合、利用者は yt-dlp の引数を自分で知ってシェルへ書く必要がある。まずは将来の設定画面を載せられるフル画面 TUI の骨格を用意し、画面遷移と端末復元を先に確定させたい。

過去に Ratatui の全画面描画がシェルプロンプトを上書きした経緯があるため、alternate screen と RAII guard による復元を最初の段階で担保する。

## What Changes

- **BREAKING**: 引数なしかつ stdout が TTY のとき、bootstrap の compact panel に代えてフル画面 TUI を起動する。bootstrap 自体は従来どおり実行する
- 6つの仮画面（`LOGO` / `RESULT` / `OPTIONS` / `OUTPUT DIRECTORY` / `URLs` / `RUN`）を順番に表示する。各画面はタイトル・枠・フッターだけの仮描画で、実データは表示しない
- キー操作（Enter=次へ / Esc=前へ / q=終了）と、フッターボタンのマウスクリックを実装する
- alternate screen / raw mode / mouse capture を RAII で管理し、成功・失敗・キャンセルのどの経路でもシェルプロンプトへ戻す
- 引数あり起動と非 TTY 起動は既存の pass-through / 行出力を完全に維持する
- 設定値の永続化、オプション一覧の取得、yt-dlp の実行画面の実処理はこの change では行わない

## Capabilities

### New Capabilities

- `tui-wizard`: 引数なし TTY 起動時の対話型フル画面 UI。仮画面の順序、キー／マウス操作、端末モードの復元を規定する

### Modified Capabilities

- `cli-foundation`: 引数なし TTY 起動の契約を「bootstrap のみ」から「bootstrap を実行した上で TUI を起動」へ変更する
- `cli-progress-display`: 全画面描画・raw mode・alternate screen・`Terminal::clear()` の禁止を compact panel 経路（引数あり TTY／非 TTY）に限定し、フル画面 TUI 経路を明示的に除外する

## Impact

- `Cargo.toml`: `crossterm` を直接依存へ追加する
- `src/app.rs`: 引数と TTY 判定による既存経路／TUI 経路の分岐を追加する
- `src/ui/tui/`（新規）: 画面ルーター、6つの仮画面、入力と端末ガード
- `openspec/specs/cli-foundation/spec.md`、`openspec/specs/cli-progress-display/spec.md`: 契約の範囲を更新する
- 既存の `video` / `startup` / `core::progress` のロジックは変更しない
