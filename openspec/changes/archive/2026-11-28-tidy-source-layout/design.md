# Design

## Context

動機は `proposal.md` を参照。3回の change で論理境界は整ったが、物理配置は `src/` に19個の .rs がフラットに並び、テストは3モジュールだけ分離済みで残り13はインラインという中途半端な状態。最初の `model/`（pure）案は `state.rs` / `workspace.rs` が `std::fs` を呼んでおり前提が誤りだった。Pure/IO 分離を採用しつつ、細かすぎるファイルを統合し、テストは標準的なモジュール解決でレイヤごとにまとめる。

## Goals / Non-Goals

**Goals:**

- `core/` が真に IO ゼロであることを構造で表現する
- 外部 IO（fs / process / HTTP）を `infra/` に集約する
- モジュール root とテスト配置を Rust の標準的な解決に乗せる（`#[path]` を使わない）
- 1ファイル1変更理由、ただし細かすぎるファイルは作らない

**Non-Goals:**

- 挙動・出力・表示の変更
- 新しい機能や依存の追加
- spec の変更（`skip_specs: true`）
- `tests/bootstrap.rs`（integration）の内容的な見直し（最終ゲートで判断）

## Decisions

### 1. 層と feature でディレクトリを切る

```
src/
  main.rs  lib.rs  app.rs  cli.rs  phase.rs  video.rs
  core.rs        module root: pub mod layout/state/verify/versions/progress/events/result + mod tests
  core/          layout state verify versions progress events result tests
  infra.rs       module root: pub mod workspace/http/github/process/install + mod tests
  infra/         workspace http github process install tests
  startup/mod.rs orchestration + mod tests
  startup/       mod context stages runtime ytdlp tests
  ui/mod.rs      ループ + PanelWriter + mod tests
  ui/            mod render tests
  cli.rs         + mod tests -> cli/tests.rs
```

依存方向: `app → startup / video / ui / infra`、`startup → core / infra`、`ui → core`、`infra → core`、`core → なし`。

代替案 A: `model/` を pure と定義して state/workspace をそのまま置く。却下。IO が混入し層の意味が崩れる。
代替案 B: `platform.rs` / `store.rs` / `writer.rs` を独立させる（案2）。却下。50〜100行のファイルが増え読みづらいため。

### 2. Pure と IO を統合しつつ分離する

| 現在 | 分割先 |
|---|---|
| `platform.rs` の `Platform` / asset 名 + `workspace.rs` の `RuntimePaths` | `core/layout.rs` に統合 |
| `state.rs` の `Component` / `State` / `needs_check` / `mark_*` | `core/state.rs` |
| `state.rs` の `load` / `save` + `workspace.rs` の `discover` | `infra/workspace.rs` に統合 |
| `versions.rs` の `Tool` / `VersionLine` / `tool_paths` / `first_line` | `core/versions.rs` |
| `versions.rs` の `run_version` / `process_output` / `check_all` | `infra/process.rs` |

`core/` の非テストコードに `std::fs` / `tokio::fs` / `Command::new` が無いことをゲートで検証する。

### 3. 複数責務ファイルを裁断する

| 現在 | 移動先 |
|---|---|
| `bootstrap.rs`: `BootstrapPlan` / `BootstrapContext` / `local_tools` | `startup/context.rs` |
| `bootstrap.rs`: `run` / `orchestrate_with` / `BootstrapRunner` / `result_rows` / `cleanup` | `startup/mod.rs` |
| `bootstrap.rs`: `impl Stage::execute`（8アーム） | `startup/stages.rs` |
| `runtime.rs`: `remove_dir` / `remove_file` | `startup/mod.rs` の cleanup と同居 |
| `ui.rs`: `run` / `run_panel` / `run_plain` + `PanelWriter` + ANSI | `ui/mod.rs` |
| `ui.rs`: `render_panel` + 行ビルダー + buffer 描画 | `ui/render.rs` |
| `progress.rs`: `Stage` / `StageStatus` / `Outcome` / `ProgressState` / `apply` | `core/progress.rs` |
| `progress.rs`: `ResultKey` / `ResultRow` / `ResultData` | `core/result.rs` |
| `progress.rs`: `ProgressEvent` / `EventShape` / `EventSink` / `Phase` / `StepRef` / `Completion` | `core/events.rs` |

`ui/writer.rs` は作らず `PanelWriter` は `ui/mod.rs` に置く。

### 4. 改名と重複 DTO の統合

| 旧 | 新 | 理由 |
|---|---|---|
| `integrity.rs` | `core/verify.rs` | checksum/manifest 検証であることを明示 |
| `archive.rs` | `infra/install.rs` | ZIP展開・atomic install。repo 直下の `archive/` との同名も解消 |
| `net.rs` | `infra/http.rs` | HTTP transport であることを明示 |
| `download.rs` | `video.rs` | yt-dlp を実行して動画を得るフェーズであることを明示 |
| `runtime.rs` / `ytdlp.rs` の Release DTO | `infra/github.rs` に統合 | 同じ GitHub API の型を1箇所に |
| `runtime.rs` の残留 | `startup/runtime.rs` | フェーズ実装 |
| `ytdlp.rs` の残留 | `startup/ytdlp.rs` | フェーズ実装 |
| `runtime.rs` の `compare_components` | `core/verify.rs` | 純粋関数 |

### 5. テストはレイヤごとの `tests.rs` にまとめる

`#[path]` は使わない。Rust の標準的なモジュール解決を使う。

```rust
// src/core.rs
pub mod layout;
// ...
#[cfg(test)]
mod tests;          // -> src/core/tests.rs

// src/startup/mod.rs
#[cfg(test)]
mod tests;          // -> src/startup/tests.rs

// src/cli.rs
#[cfg(test)]
mod tests;          // -> src/cli/tests.rs
```

テスト Files は `core/tests.rs` / `infra/tests.rs` / `startup/tests.rs` / `ui/tests.rs` / `cli/tests.rs` の5つ。旧 `src/bootstrap/tests.rs` / `src/ui/tests.rs` / `src/progress/tests.rs` の内容はそれぞれ `startup/tests.rs` / `ui/tests.rs` / `core/tests.rs` へ統合する。

代替案: `src/tests/` に13ファイルを置き `#[path]` で参照する（案4）。却下。特殊なパス指定が必要で、レイヤとの対応も不明確になるため。

### 6. パスは各 step で正式形へ更新する

`lib.rs` には `pub mod core; pub mod infra; pub mod startup; pub mod ui;` を宣言するが、**旧モジュール名への alias は作らない**。各 step でファイルを移動したら、同じ step 内で `use crate::X` を正式パスへ書き換える。compiler が各ゲートの `cargo build` で取り残しを検出するため、2段階の移行は不要。

| 旧パス | 正式パス |
|---|---|
| `crate::platform` | `crate::core::layout` |
| `crate::state` | `crate::core::state` |
| `crate::integrity` | `crate::core::verify` |
| `crate::progress` | `crate::core::progress`（split 型は下記の再エクスポート経由） |
| `crate::versions` | `crate::core::versions` / `crate::infra::process` |
| `crate::net` | `crate::infra::http` |
| `crate::workspace` | `crate::infra::workspace` |
| `crate::archive` | `crate::infra::install` |
| `crate::runtime` | `crate::startup::runtime` |
| `crate::ytdlp` | `crate::startup::ytdlp` |
| `crate::bootstrap` | `crate::startup` |
| `crate::download` | `crate::video` |
| `crate::ui` | `crate::ui`（`ui/mod.rs` になるので参照は不変） |

**split 型の `pub use` は別目的で残す**。これは旧パスを生かすためではなく、子モジュールの `use super::*` を維持するためである。

```rust
// core/progress.rs
pub use super::events::{Completion, EventShape, EventSink, Phase, ProgressEvent, StepRef};
pub use super::result::{ResultData, ResultKey, ResultRow};

// startup/mod.rs
pub use context::{BootstrapContext, BootstrapPlan};

// ui/mod.rs
pub use render::*;
```

`startup/tests.rs` と `ui/tests.rs` の `use super::*` がこれで動く。`compare_components` は `verify::compare_components` へ更新する。

## Risks / Trade-offs

- [production が19 → 約27ファイルに増える] → 細かすぎる分割を統合して抑制。過剰分割はレビューでさらに調整
- [`core/` に IO が混入] → 各ゲートで `rg 'std::fs|tokio::fs|Command::new' src/core`（テスト除く）が0件を確認
- [module root を忘れる] → S1 で `core.rs` / `infra.rs` を作成するタスクを最初に置き、ゲートで `cargo build` を確認
- [旧パスが取り残される] → 各 step の `cargo build` が全 `use crate::X` を検出。ゲートで旧パスの `rg` が0件であることも確認
- [挙動が静かに変わる] → 全ゲートで fmt/build/test と platform・runtime directory 行の一致を確認

## Migration Plan

1. `S1` module root と core レイヤ、state / layout / versions / progress の分割 → gate
2. `S2` infra レイヤ（workspace / http / github / process / install）→ gate
3. `S3` startup レイヤ（mod / context / stages / runtime / ytdlp）→ gate
4. `S4` ui レイヤ（mod / render）→ gate
5. `S5` video 改名・テスト集約・エイリアス整理・最終受入 → gate

各 step は1 commit。ゲート失敗時はその commit を revert する。

## Open Questions

- `tests/bootstrap.rs`（integration、13行）は source 文字列検査のみ。残すか不要とするかは最終ゲートで判断する。
