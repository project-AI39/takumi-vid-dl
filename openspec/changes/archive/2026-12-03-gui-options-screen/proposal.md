# Proposal

## Why

引数なし起動でフル画面 GUI を提供する計画 (gpui-kit 採用) の第 1 歩として、最も情報量が多い「オプション指定画面」を 1 ページとして完成させる。CLI / ASCII 追記行ルートは不変のまま、引数なし起動だけが GUI ウィンドウを開く。gpui-kit 0.12.0 は Windows でビルド・起動可能であることを検証済み (2026-12-03)。

## What Changes

- `Cargo.toml` に `gpui-kit = "0.12"` を追加する (component feature 既定 on)。
- `main.rs` に起動モード分岐を追加する: 引数が空かつ stdout が TTY の場合のみ GUI モード、それ以外は既存 CLI ルート。
- `src/ui/gui/` (新規) に GPUI ベースの Options ページを実装する。base 画面 (コマンド入力 + 戻る/次へ) と 2 つのポップアップ (プリセット一覧 / テンプレート一覧) から構成する。
- bootstrap 済み yt-dlp への `--help` 実行・パース (`parse_help`)、オプション挿入、フォーカス管理、キー操作を GUI に移植する (旧 `src/ui/tui/options.rs` の pure logic を reuse)。
- tokio runtime を background thread で起動し、`watch::Receiver<ProgressState>` と `std::sync::mpsc` で GUI スレッドへ橋渡しする。
- `src/app.rs` に `run_gui` を追加し、bootstrap 完了を待ってから Options ページを表示する。
- 旧 6 画面のうち、本 change では Options ページのみを実装する。Logo / Result / OutputDirectory / Urls / Run は後続 change で接続する。

## Capabilities

### New Capabilities

- `gui-wizard`: 引数なし起動時の GPUI ベース対話 UI。本 change では Options ページ (コマンドビルダー + プリセット/テンプレート選択ポップアップ) の挙動を規定する。後続 change で他ページを追加する。

### Modified Capabilities

なし (CLI 契約は不変)。

## Impact

- Affected code: `Cargo.toml`, `src/main.rs`, `src/app.rs`, `src/ui/` (新規 `gui/` モジュール)。
- Dependencies: `gpui-kit 0.12` (および推移的依存 ~150k SLoC)。ビルド時間 +2〜3 分、バイナリサイズ増。
- Unchanged: `src/core/*`, `src/startup/*`, `src/video/*`, `src/infra/*`, `src/phase.rs`, `src/cli.rs`, 既存 ASCII CLI ルート。
- Windows subsystem は Phase 1 では console のまま (GUI モードでもコンソール窓が開く)。release polish は後続 change。
- Risk: tokio ↔ GPUI のスレッド橋渡し (watch + mpsc) の動作検証が必要。Phase 1 の最初の spike で確認する。