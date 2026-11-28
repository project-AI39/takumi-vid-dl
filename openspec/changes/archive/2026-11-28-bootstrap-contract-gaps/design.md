# Design

## Context

動機は `proposal.md - Why` を参照。現状は `core` / `infra` / `startup` / `app` の4層で、preflight の `workspace::discover()` が `<exe-dir>/.takumi-vid-dl/` 配下に `runtime/` と `tmp/` を作り、state は `bootstrap-state.json` に永続化される。bootstrap の段階実行は `PhaseRunner` / `run_phase` が担当し、8段階×3結果のイベント列オラクル（6561 通り）が公開順を固定している。ダウンロード phase は骨格だけで、URL は入力できない。

spec は既に正しく、実装だけが3点で未達であるため、この change では spec delta を作らず `skip_specs: true` とする。外部から見える正常系の出力・表示・終了コードは不変でなければならない。

## Goals / Non-Goals

**Goals:**

- `runtime-bootstrap` の3つの未達 requirement を実装で満たす
- 一時成果物の所有権を run スコープへ移し、全終了パスで残置しない
- 確認結果の state 確定を適切な段階へ移し、同一版確認と更新成功の両方で `last_updated_at` を進める
- 将来の download phase が失敗しても UI task を必ず join する
- 上記に必要な最小限の内部整理だけを行う

**Non-Goals:**

- URL / yt-dlp 引数の解釈、プロセス起動、download の表示（将来の `video-download` change）
- `ProgressState` の多フェーズ一般化
- フェーズ ライフサイクルイベントの `run_phase` への集約（`app` の join 修正のみ）
- UI 描画・Ratatui パネルの変更
- CI / README / state ファイルのアトミック書き込み

## Decisions

### 1. 旧配置の移行は `discover()` に置く

`<exe-dir>/runtime/` と `<exe-dir>/yt-dlp/` を検出したら、内容を `<exe-dir>/.takumi-vid-dl/runtime/` へ移し、空になった旧ディレクトリを削除する。移動は `rename` を優先し、異なるデバイス等で失敗した場合は copy + delete にフォールバックする。ダウンロードは常に `<exe-dir>/.takumi-vid-dl/tmp/` へ書き、検証後に `runtime/` へ配置する既存の流れは維持する。

- 代替案 A: 警告だけ出して手動移行を促す → 却下。spec の scenario が満たされないため。
- 代替案 B: 旧パスを fallback 参照する → 却下。配置の単一情報源が壊れ、`<exe-dir>/runtime/` を残すため。
- 衝突ルール: 移行先に同名ファイルが既にある場合は上書きせず、preflight を明示的な理由で失敗させる。自動マージは行わない（版比較の別ルールを新規に作ることになるため）。

### 2. state 確定は「同一版」と「更新」で経路を分ける

spec の判定ルールは次を要求する。(a) 同一版と確認した場合はダウンロードせず `last_updated_at` を進める、(b) 新版は取得・検証・配置が成功したときだけ進める、(c) 失敗時は据え置く。したがって単純に install へ集約しても、確認段階へ全移動させても (b)(c) または (a) のどちらかが破られる。

- 同一版（`changed` に含まれないコンポーネント、yt-dlp なら `installed == tag && binary.is_file()`）: 確認段階 `RuntimeChecksum` / `YtdlpDownload` で `mark_updated` を呼び、state を保存する
- 新版（`changed` に含まれるコンポーネント）: 従来どおり `install_staged()` / `install_ytdlp()` の成功後に `mark_updated` を呼ぶ
- `last_checked_at` は API 要求を行った時点で進める（spec のルールどおり）

これにより `ytdlp_current` は「同一版確認」を表す値として実際に消費され、死に状態ではなくなる。ローカル版のスナップショットは `BootstrapContext::local_tools()` の1箇所から導き、`install_staged()` 内の再計算と `confirmed_latest` の重複判定を消す。

- 代替案 A: install 段階の `changed.is_empty()` 早期 return を外すだけ → 却下。yt-dlp 側で同じ問題が残り、責務も誤配置のまま。
- 代替案 B: orchestrator で全コンポーネントを最後に確定する → 却下。部分失敗時にどの版を確定してよいかの判定が難しくなる。

### 3. 一時成果物は `tmp/<run-id>/` に閉じ込める

`run-id` は PID と開始時刻から生成し、`Workspace` が保持する。`http::download_to_file()`、`extract_staged()` の展開ディレクトリ、`install_from_file()` / `copy_file_atomically()` の `.tmp` はすべてこのディレクトリ配下に作る。`cleanup()` は ctx に登録されたハンドルに依存せず、run ディレクトリを再帰削除する。ctx の成果物パスは配置処理用に残すが、cleanup の入力には使わない。

- 代替案 A: 各 producer が失敗時に自身で削除する → 却下。4箇所の規律に依存し、取りこぼしが再発しやすいため。
- 代替案 B: 起動時に `tmp/` 全体を削除する → 却下。別インスタンスの成果物を消す危険があるため。

### 4. `app::run()` は常に UI を join する

download phase の結果を `?` で即座に返す代わりに、bootstrap と download の結果を変数へ収め、`drop(tx)` と `ui_task.await` を全経路で実行してから返す。`run_phase` の失敗時イベント列は現状のまま維持する。

### 5. 最小限の内部整理

- `startup::run()` / `app::run()` / `orchestrate_with()` の未使用 `Vec<String>` 戻り値を削除する。この戻り値を検証している `close-bootstrap-test-gaps` のテストは、公開済み `ResultRow` 列を検証する形へ更新する
- `Args::parse_from(iter)` を用意して argv を注入可能にする。URL の解釈は行わない
- `workspace::save()` など async タスク内の同期 fs を `spawn_blocking` 側へ寄せ、スピナーが止まらない境界を統一する

## Risks / Trade-offs

- [旧配置の移動途中で失敗する] → ファイル単位で rename し、失敗時は理由を報告して preflight を打ち切る。既に移動済みのファイルの自動ロールバックは行わない（手動で復旧可能と明記する）
- [state 確定を2経路に分けることで重複/欠落が生じる] → `changed` に含まれるかどうかだけを分岐条件にし、両経路を通るケースを作らない。同一版・新版・失敗の3ケースを unit test で固定する
- [run-id ディレクトリ化で既存テストの成果物パスが壊れる] → `InjectedArtifacts` と cleanup 検証を run ディレクトリ配下へ更新し、末尾にディレクトリが存在しないことを検証する
- [6561 イベント列が変わる] → イベント発行順は一切変更しない。`Vec<String>` 削除時はオラクルの変異確認（二重 emit で失敗すること）も再実行する
- [移行対象が巨大なバイナリ] → rename を優先し copy を避ける。copy フォールバックは異デバイス時のみ

## Migration Plan

1. S1: preflight と旧配置移行、`tmp/<run-id>/` の導入 → ゲートで既存出力との一致と一時ディレクトリの空を確認
2. S2: state 確定の分離とローカル版の集約 → 同一版・新版・失敗の state を検証
3. S3: app の join 修正と未使用戻り値・argv 境界の整理 → 6561 オラクルと変異確認を再実行
4. S4: 最終ゲート（`cargo fmt --check` / `cargo build` / `cargo test` / 非TTY の ANSI・bareCR なし / 実 TTY のユーザー確認）

各 step は1 commit とし、ゲート失敗時はその commit を revert する。

## Open Questions

なし。入力形式 `URL -- <yt-dlp argv...>` と download 出力を plain line にする決定は、将来の `video-download` change の前提として確定済みであり、この change の spec・設計・タスク分割には影響しない。
