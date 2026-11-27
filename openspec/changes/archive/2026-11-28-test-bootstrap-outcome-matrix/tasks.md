# Tasks

## 1. 注入口の追加

- [x] 1.1 `src/bootstrap.rs` に `StageRunner` trait、`RealRunner`、`orchestrate_with` を追加し、`orchestrate` を `RealRunner` を渡す薄いラッパーにする。`cargo test bootstrap` で既存の段階テストが壊れずに通ることを確認すること。
- [x] 1.2 `orchestrate_with` が HTTP client を引数で受け取り、本番の `orchestrate` が `http::client()` を1回だけ生成して渡すようにする。`cargo build` が成功することを確認すること。

## 2. スクリプト注入とオラクル

- [x] 2.1 `Fn(Stage) -> Result<Outcome>` と呼び出しログを持つ `ScriptedRunner` を `#[cfg(test)]` モジュールへ追加する。ダウンロード・展開・プロセス起動・ファイル書き込みが発生しないことを `cargo test bootstrap` で確認すること。
- [x] 2.2 `code` を3進数8桁へデコードする関数と、桁から期待状態を直接計算する独立オラクルを `#[cfg(test)]` モジュールへ追加する。`cargo test bootstrap` で 0..6561 が8桁へ正しくデコードされることを確認すること。

## 3. 24 の可読ケース

- [x] 3.1 8段階 × 3結果の24ケースについて、期待ステータス・呼び出し順・完了段階数・スキップ数・`finished` / `error` ・Result 行を手で記述したテストを追加する。`cargo test bootstrap` で24ケースがすべて通り、先頭 failing と末尾 failing の境界ケースが含まれることを確認すること。

## 4. 6561 通りの網羅

- [x] 4.1 1本の `#[tokio::test]` で `0..3u32.pow(8)` を回し、`orchestrate_with` の最終状態をオラクルと突き合わせるテストを追加する。アサーション文言にケース番号とデコード結果を含める。`cargo test bootstrap` で6561ケースがすべて通ることを確認すること。
- [x] 4.2 preflight と state をループ外で1回だけ作って各ケースへ clone し、テスト用一時ディレクトリを終了時に削除する。`cargo test bootstrap` の後に一時ディレクトリが残らないことを確認すること。

## 5. 全体検証

- [x] 5.1 `cargo fmt --check` / `cargo build` / `cargo test` を実行し、既存テストを含めてすべて成功することを確認すること。
- [x] 5.2 新規網羅テストの実行時間を計測し、数秒以内に収まることを確認すること。ネットワーク・ファイルシステム・外部プロセスへのアクセスがテスト内にないことをコードレビューで確認すること。

## Workflow follow-up

- レビュー後に sync / archive / commit を依頼された場合のみ実施する。
