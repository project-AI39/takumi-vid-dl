# Tasks

## 1. Output 境界の導入

- [x] 1.1 `src/ui.rs` に `Output<W, E>` を定義し、`out` / `err` / `stderr_lines` を所有させる。verify: `Output::new(Vec::new(), Vec::new())` が構築できる unit test が pass すること
- [x] 1.2 `PlainLineSink` の `LineSink` 実装を `Output` へ移し、`LOG` 行の書式を維持する。verify: stdout/stderr の `LOG` 行を検証する既存 test が pass すること
- [x] 1.3 `Output::render(&self, rx)` を `run_ascii_lines` から抽出し、`&self` で呼べるようにする。verify: `Vec<u8>` を writer にした render test が pass すること

## 2. app.rs の単一出力経路化

- [x] 2.1 `app.rs` で `Output::new(stdout(), stderr())` を生成し、`tokio::spawn` を `tokio::join!` に置き換える。verify: `cargo build` が通り、実端末で引数あり／なしともに出力が出ること
- [x] 2.2 bootstrap と download が同じ `&Output` を共有することを確認する。verify: download の `LOG` 行が `Output` 経由で出る unit test が pass すること
- [x] 2.3 `result_label` の `stderr_lines` を `Output::stderr_lines()` から取得する。verify: WARN 判定の test が pass すること

## 3. 未使用状態・イベントの削除

- [x] 3.1 `DownloadDisplay` から `logs` / `issues` / `stderr_lines` を削除する。verify: `cargo build` が通ること
- [x] 3.2 `ProgressEvent::DownloadLine` / `DownloadIssue` と `EventShape` の対応 variant を削除する。verify: `cargo build` と event shape test が pass すること
- [x] 3.3 `StateLineSink` と `wrap_text` を削除する。verify: `cargo build` が通り、残余参照が 0 であること
- [x] 3.4 削除に伴うテスト期待値を更新する。verify: `cargo test` が失敗 0 であること

## 4. ラベル定義の集約

- [x] 4.1 `ResultKey::cli_label()` を `label()` へリネームし、表示用正規ラベルを定義する。verify: `label()` の test が pass すること
- [x] 4.2 `panel_label()` と `ResultRow::cli_line()` を削除する。verify: 残余参照が 0 であること
- [x] 4.3 `ui.rs` の `RuntimeDirectory` / `YtdlpDirectory` 上書きを廃止し `row.key.label()` を使う。verify: Runtime 行の出力が現状と同一であること
- [x] 4.4 Runtime 行描画の重複を 1 ヘルパーへ集約する。verify: 2箇所の同一ロジックが消えていること

## 5. ドキュメント

- [x] 5.1 README の表示例と表を現在の実装（`--- [ ... ]`、RESULT 1行、`[ OK ]` / `[ ERROR ]`）へ更新する。verify: README に旧表記が残っていないこと

## 6. ゲート

- [x] 6.1 `cargo fmt --check` exit 0、`cargo build` warning 0、`cargo test` 失敗 0、`cargo clippy --all-targets` warning 0、`openspec validate --all --strict` 全件 pass。verify: 5つのコマンドがすべて成功すること
- [x] 6.2 実端末で引数あり／なしの両方を起動し、ASCII 追記行が現状と同一であることを確認する。verify: ユーザーが「問題なし」と確認すること

## Workflow follow-up

- verify → archive → commit の順で締める（spec 変更がないため sync は不要）。
- push は明示的な指示があるまで行わない。

## Gate results

- cargo fmt --check: exit 0
- cargo build: warning 0
- cargo test: unit 110 pass
- cargo clippy --all-targets: warning 0
- openspec validate --all --strict: 6 items pass
- 実端末確認: 引数あり／なしともに同一の ASCII 表示
