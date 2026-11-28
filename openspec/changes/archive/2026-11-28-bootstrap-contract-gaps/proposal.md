# Proposal

前提: `openspec validate --all --strict` は7 spec すべて valid だが、実装との照合で `runtime-bootstrap` の3 requirement が未達だった。今は bootstrap を契約どおりに仕上げ、将来の yt-dlp 接続の土台を固める段階であり、ダウンロード機能自体は含まない。

## Why

`runtime-bootstrap` spec は「旧配置の移行」「同一版確認時の `last_updated_at` 進行」「全終了パスでの一時成果物削除」を要求しているが、いずれも実装されていない。archive の design では決定済みだったものの、tasks が手動手順に置き換えたため完了と見なされ、open spec の妥当性検査では検出されなかった。このまま yt-dlp を接続すると、state と一時ファイルの取り扱いが不正なままになる。

## What Changes

- `workspace::discover()` で `<exe-dir>/runtime/` と `<exe-dir>/yt-dlp/` の旧配置を検出し、`<exe-dir>/.takumi-vid-dl/runtime/` へ移動して旧ディレクトリを残さない。ダウンロードは常に `<exe-dir>/.takumi-vid-dl/tmp/` へ書き込み、検証後に `runtime/` へ配置する流れを維持する
- state の確定を確認段階（`RuntimeChecksum` / `YtdlpDownload`）へ移し、リリース側と同一版と確認した場合も `last_updated_at` を進める。install 段階は変更対象のファイル配置だけを担当する
- 一時ダウンロードを `tmp/<run-id>/` に閉じ込め、bootstrap の成否にかかわらずディレクトリごと削除する。取得途中や検証失敗で登録前に残る partial ファイルをなくす
- `app::run()` の download phase が失敗しても `drop(tx)` と UI task の join を必ず通す
- 上記の修正に乗せて最小限の内部整理を行う。未使用の `Vec<String>` 戻り値を削除し、ローカル版の比較を一箇所へ集約し、`Args::parse_from` で argv を注入可能にし、同期 fs を async 境界外へ寄せる。URL の解釈はまだ行わない

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。既存 spec が要求する挙動へ実装を合わせるだけなので、`.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 変更: `src/infra/workspace.rs`、`src/infra/http.rs`、`src/infra/install.rs`、`src/infra/process.rs`、`src/startup/mod.rs`、`src/startup/context.rs`、`src/startup/stages.rs`、`src/startup/runtime.rs`、`src/startup/ytdlp.rs`、`src/app.rs`、`src/cli.rs`、`src/core/result.rs`
- テスト: 既存の cleanup / state / 6561 パターン検証を更新し、旧配置移行・confirmed-latest・一時ディレクトリ空を新たに検証する
- 外部挙動: 正常系の出力・表示・終了コードは不変。失敗時の残置ファイルと state 時刻が仕様どおりになる
- CI / README / ダウンロード実装は対象外（別 change）
