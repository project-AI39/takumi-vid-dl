# Proposal

## Why

bootstrap は動作しているが、ドメイン型の所属とパスの知識が複数モジュールに分散し、HTTP が UI の progress モジュールに依存する逆転も残っている。次にダウンロード処理を追加する前に、挙動を一切変えずに土台を整理する必要がある。

## What Changes

- `TempArtifact` を `progress.rs` から `net.rs` へ移し `DownloadedFile` に改名する。HTTP が progress を参照する逆依存を解消する
- `verify::Tools` を `integrity.rs` の `ToolVersions` へ移動する
- `BootstrapContext` と `BootstrapPlan` を `bootstrap.rs` へ移動し、`progress.rs` を状態と結果表示だけの純粋モジュールにする
- `preflight.rs` を `workspace.rs` へ統合し、`RuntimePaths` によって node / ffmpeg / yt-dlp のパス生成を一箇所へ集約する
- 未使用の `download_bytes(label)`、`runtime::asset_name`、`tool_paths` の `let _ = platform` を削除する
- 大きなテストモジュールを `bootstrap/tests.rs` / `ui/tests.rs` / `progress/tests.rs` へ分離する
- CLI の出力・終了コード・端末表示は一切変更しない

## Capabilities

### New Capabilities

（なし）

### Modified Capabilities

（なし。挙動を変えない純粋リファクタのため `.openspec.yaml` で `skip_specs: true` を設定する）

## Impact

- 変更: `src/*.rs` の配置、import、テストモジュールの配置
- 依存方向: `net` / `bootstrap` / `runtime` / `ytdlp` が `progress` を参照しなくなる
- 外部契約: なし。引数なし起動の出力と表示は不変
