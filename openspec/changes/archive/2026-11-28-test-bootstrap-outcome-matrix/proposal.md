# Proposal

## Why

bootstrap の fail-fast は「ある段階が失敗したら後続へ進まない」という重要な保証だが、現在のテストは失敗ケースを1通りしか叩いていない。8段階それぞれが成功・失敗・スキップのどれにもなり得ることを考えると、注入した結果の組合せ 3^8 = 6561 通りを網羅すれば、どの入力スクリプトでも状態が正しく確定することを証明できる。実 I/O を伴わずに高速・決定的に回せるテストが必要である。

## What Changes

- `orchestrate` を段階実行手段 `StageRunner` に対して generic 化した `orchestrate_with` を追加する。本番は `Stage::execute` へ委譲するだけであり、挙動は変えない
- HTTP client を `orchestrate_with` の引数へ移し、テストでは1個を共有する（6561回の Client 生成を避ける）
- テスト用に `ScriptedRunner` を追加する。段階へ割り当てた `Done` / `Skipped` / `Err` を即座に返すだけで、ダウンロード・展開・プロセス起動・ファイル書き込みは行わない
- 8段階 × 3結果の24ケースを可読な形で追加し、期待値を手で記述する
- 3^8 = 6561 通りを1本の `tokio::test` のループで回す網羅テストを追加する。3進数から段階結果へデコードする
- 期待値は `ProgressState` の集計メソッドを使わず、入力の桁から直接計算する独立したオラクルで求める
- アサーションにはケース番号とデコード結果を含め、失敗時に原因ケースを特定できるようにする

## Capabilities

### New Capabilities

なし

### Modified Capabilities

- `runtime-bootstrap`: `bootstrap の fail-fast`  requirement に、全段階の結果組合せに対して「呼び出しが最初の失敗で止まり、後続が未実行として確定し、成功・スキップだけが完了段階数に数えられる」受入シナリオを追加する

## Impact

- `src/bootstrap.rs`: `StageRunner` / `orchestrate_with` / `ScriptedRunner` の追加とテストモジュールの拡充
- 依存クレートの追加はなし
- 本番の bootstrap 挙動、CLI 表示、state ファイル形式、公開 API は変更しない
- テストはネットワーク・ファイルシステム・外部プロセスを使用しないため、決定的に高速に実行できる
