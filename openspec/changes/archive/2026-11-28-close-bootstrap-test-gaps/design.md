# Design

## Context

前回の change で `StageRunner` / `orchestrate_with` による注入と 6561 通りの状態遷移テストを導入した。精査の結果、状態遷移自体は網羅されている一方、オーケストレータの副作用（cleanup）、watch の公開列、UI ループの終了条件、Result のバージョン行は検証されていない。またオラクルは狭い24ケースしか独立検証していない。詳細は proposal.md - Why を参照。

## Goals / Non-Goals

**Goals:**

- cleanup を成功・失敗の両方で、3種類すべての成果物について実オーケストレータ経由で検証する
- オラクルを混合パターンでも独立検証する
- パネル側 UI ループと、`finished` での終了をテストする
- テストが検証している対象と artifacts の記述を整合させる

**Non-Goals:**

- 本番の bootstrap / UI / state の挙動変更
- 新規依存クレートの追加
- 実ネットワークや実バイナリを使うテストの追加
- アーカイブ済み change の artifacts 書き換え（表現の修正は本 change の artifacts で行う）

## Decisions

### 1. 成果物注入は `ScriptedRunner` の setup クロージャで行う

`ScriptedRunner::new` に `Fn(&mut BootstrapContext)` の setup を追加し、結果を返す前に一時 ZIP / yt-dlp / 展開ディレクトリのパスを `ctx` へ設定できるようにする。パスは `TestRoot` の `temp_root` 配下に作る。

**alternatives:**

- テスト後に `BootstrapContext` を組み立て直す方法は `orchestrate_with` の終了経路を通らないため却下
- 本番 `Stage::execute` を使う方法は I/O が発生し網羅性を保てないため却下

検証は `orchestrate_with` が返った後に3種類のパスすべての不在を確認する。6561 通りのループは高速性を保つため setup なしのままにし、cleanup 検証は専用の成功・失敗ケースで行う。

### 2. オラクルの独立検証は混合ケースを手書きで足す

可読ケース表のうち8つの同一 Done 行を、`[S,S,F,D,...]`、`[F,S,D,...]`、全スキップのような混合パターンへ置き換える。各ケースで手書き期待値と `expected_from_script` の一致を検証する。Done の各段階単体は 6561 網羅側で引き続きカバーされる。

### 3. UI パネルループは writer 注入でテスト可能にする

`ui::run` のパネル側ループを `run_panel(rx, writer, ticker)` のような形へ切り出し、`PanelWriter<W: Write>` を差し替え可能にする。`run()` は TTY 判定と既定 writer の選択だけを行う薄いラッパーに留める。テストは `Vec<u8>` writer へ完了状態を送り、ループが終了して最終パネルが描画されることを検証する。

非 TTY 側だけを通っている `ui_run_closes_when_channel_closes` は `run_plain_closes_when_channel_closes` へ改名し、実態と一致させる。

**alternatives:**

- `stdout()` を差し替える方法はグローバル状態を触り並列テストと競合するため却下

### 4. watch の公開列は購読タスクで記録する

`run_script` に任意のコレクタを有効化するオプションを付け、`orchestrate_with` 実行前に cloned receiver を受け取るタスクを起動して、各 `changed()` ごとの状態を記録する。完了後は sender が drop されるためコレクタを await し、段階ごとに `Running` → 確定の順で1回だけ公開されていることを検証する。

**alternatives:**

- テスト側で `send_modify` をフックする方法は本番コードへテスト用分岐を入れる必要があり却下

### 5. Result のバージョン行は setup クロージャで注入する

Decision 1 の setup で `ctx.versions` にも値を設定できるようにし、失敗時の Result にバージョン行が含まれることを検証する。期待値オラクルは先頭2行に加えてバージョン行も検証できるよう拡張する。

### 6. I/O の記述は「網羅ループ内」に限定する

アーカイブ済み change は変更しない。本 change の design / tasks では「6561 通りのループ内は I/O なし、テスト setup / teardown では一時ディレクトリの作成・削除を行う」と明記する。

### 7. 戻り値と公開状態の一致を検証する

`run_script` が受け取った `Vec<String>` と `ProgressState.result.lines` が成功時に一致することをアサーションに追加する。失敗時は partial Result が公開されていることのみを検証する。

### 8. helper を不正入力に強くする

- `assert_state` で `stages[].0` を `Stage::ALL` と比較し、段階 ID と順序も検証する
- `expected_from_codes` で、最初の `fail` より前に `halt` がないこと、最初の `fail` 以降がすべて `halt` であることを検証し、不正な表なら panic する
- 同一 Done 行の重複を混合ケースへ置き換える（Decision 2）

## Risks / Trade-offs

- **[UI のリファクタが本番描画を壊す]** → `run()` は TTY 判定と writer 選択だけに留め、描画ロジック自体は変更しない。`cargo test` と実 TTY の起動で確認する
- **[コレクタの競合]** → sender が `orchestrate_with` の返却時に drop されるため、コレクタは完了まで await してから検証する
- **[cleanup テストで I/O が増える]** → 6561 ループ外の専用ケースだけに限定し、`TestRoot` の Drop ガードで残置しない
- **[オラクルの完全な独立性は仍然として限定的]** → 混合ケースを手書きで追加して検出率を上げる。全入力を手書きすることはしない
- **[非 TTY テストの改名で既存テスト名が変わる]** → 内部テスト名のみで、公開 API と挙動には影響しない

## Migration Plan

ランタイム移行は不要。実装後に `cargo fmt --check` / `cargo build` / `cargo test` を実行し、既存テストが壊れていないことを確認する。実 TTY で起動表示が従来どおりであることも確認する。

## Open Questions

なし
