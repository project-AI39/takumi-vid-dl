# Spec Delta

## MODIFIED Requirements

### Requirement: CLI バイナリのビルド

リポジトリルートの Cargo ワークスペース (`members = [".", "src-tauri"]`) から単一バイナリ `takumi-vid-dl-gui` をビルドできなければならない（SHALL）。`src/main.rs` は存在せず、Tauri バイナリが CLI/GUI 両モードの唯一の入口である。`target/` はワークスペースで単一化する。

#### Scenario: バイナリの生成

- **WHEN** `cargo build --manifest-path src-tauri/Cargo.toml` を実行する
- **THEN** `takumi-vid-dl-gui` バイナリが生成され、実行可能である

### Requirement: 引数なし起動時の bootstrap 実行

引数なしで起動した場合は GUI モード (Tauri) で bootstrap およびバージョン確認を実行しなければならない（SHALL）。引数ありで起動した場合は CLI モードで同じ bootstrap とバージョン確認を ASCII 追記行として実行しなければならない（SHALL）。いずれもフル画面 UI、alternate screen、raw mode は使用してはならない（SHALL NOT）。

#### Scenario: 既定起動

- **WHEN** 引数なしで起動する
- **THEN** Tauri ウィンドウが開き、bootstrap とバージョン確認が GUI 進捗として実行される

#### Scenario: TTY での既定起動

- **WHEN** 引数なしで stdout が端末の状態で CLI を起動する
- **THEN** フル画面 UI ではなく、GUI ウィンドウで bootstrap が実行される

#### Scenario: 引数あり起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** GUI は開かず、bootstrap とバージョン確認が ASCII 追記行として実行される
