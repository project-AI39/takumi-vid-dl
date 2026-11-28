# Tasks

前提: 直前の `tidy-source-layout` が archive 済みで、unit 76 / integration 2 を基準とする。各ゲートで `cargo run --quiet` の platform / runtime directory 行が基準と一致することを確認する（バージョン行は日次チェックとネットワークに依存するため比較対象外）。

## 1. preflight と一時ディレクトリ

- [x] 1.1 `Workspace` に run-id（PID + 開始時刻）を導入し、`http::download_to_file` / `extract_staged` / `install_from_file` / `copy_file_atomically` の一時成果物を `<exe-dir>/.takumi-vid-dl/tmp/<run-id>/` 配下へ変更する。verify: `cargo build` が通り、既存の cleanup テストが新パスへ追従して pass すること
- [x] 1.2 `startup::cleanup()` を ctx 登録済みハンドル依存から run ディレクトリの再帰削除へ変更する。verify: 成功・失敗の両方のオーケストレーション後に run ディレクトリが存在しないことを検証する unit test が pass すること
- [x] 1.3 `workspace::discover()` に旧 `<exe-dir>/runtime/` と `<exe-dir>/yt-dlp/` の検出・移動・旧ディレクトリ削除を追加する。verify: 旧配置を模した一時 root で新構造へ移り旧ディレクトリが残らない unit test が pass し、移行先に同名ファイルがある場合は preflight が理由を添えて失敗すること
- [x] 1.4 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` / `cargo run --quiet` の比較行一致 / 一時ディレクトリ残り 0 がすべて PASS — PASS（79+2 / fmt 0 / warning 0 / 比較行一致 / run-* 残り 0）

## 2. state 確定の分離

- [x] 2.1 `RuntimeChecksum` で `changed` に含まれないコンポーネント（ローカルとリモートが同一版）に対して `mark_updated` と state 保存を行う。verify: 3コンポーネント全部が同一版のとき `last_updated_at` が進む unit test が pass すること
- [x] 2.2 `YtdlpDownload` で `installed == tag && binary.is_file()` のとき `ytdlp_current` を実際に消費して `mark_updated` と state 保存を行う。verify: 同一版確認で `last_updated_at` が進み、更新失敗時は据え置かれる unit test が pass すること
- [x] 2.3 `install_staged()` 内のローカル版再計算と `confirmed_latest` の重複判定を削除し、`BootstrapContext::local_tools()` と `changed` だけから確定する形へ集約する。verify: 混在変更（1つだけ新版）と全部同一版の双方で state が正しい unit test が pass すること
- [x] 2.4 S2 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` が PASS し、同一版・新版・失敗の3ケースがいずれも仕様どおりであること — PASS（83+2 / fmt 0 / warning 0 / 同一版・混在・yt-dlp の state 検証）

## 3. アプリ境界と最小限の内部整理

- [x] 3.1 `app::run()` の download phase で `?` による早期 return をやめ、成否にかかわらず `drop(tx)` と `ui_task.await` を通す。verify: `app.rs` に download phase の早期 return が残っていないことと `cargo test` が pass すること
- [x] 3.2 `startup::run()` / `app::run()` / `orchestrate_with()` の未使用 `Vec<String>` 戻り値を削除し、`close-bootstrap-test-gaps` の一致テストを公開済み `ResultRow` 列の検証へ更新する。verify: `cargo test` が 76 unit + 2 integration で pass すること
- [x] 3.3 `Args::parse_from(iter)` を追加して argv を注入可能にし、URL 解釈は追加しない。verify: 余分な引数を拒否する既存 test が pass し、注入した argv で `parse_from` が同じ検証を行う unit test が pass すること
- [x] 3.4 async タスク内の同期 fs（`workspace::save` など）を `spawn_blocking` 側へ寄せる。verify: `cargo test` が pass し、UI ループの tick を止めない境界であることをコード確認すること
- [x] 3.5 S3 ゲートを実行し、結果を task 行へ追記する。verify: 6561 パターンのイベント列オラクルが pass し、二重 emit を一時的に注入するとオラクルが失敗すること（変異確認）を確認すること — PASS（85+2 / fmt 0 / warning 0 / 6561 pass / 変異で FAILED を確認し復元）

## 4. 最終受入

- [x] 4.1 全ゲートを通し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` 76+2 / 非TTY の ANSI・bareCR なし / 比較行一致 / 実 TTY の表示がユーザー確認で従来どおり / `openspec validate --all --strict` 7件 pass — PASS（85+2 / fmt 0 / warning 0 / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認済み / validate 9件 pass＝7 spec + 2 change / run-* 残り 0）
