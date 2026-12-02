# Design

## Context

See `proposal.md` - Why. 現行コードは `app::run()` → `run_legacy()` の単一路線で、端末 writer は `ui::Output<W,E>` が唯一所有する。bootstrap / download ロジックは `ProgressState` + `EventSink` + `watch` channel で UI から分離済み。旧 TUI は commit `12d3384` で物理削除済みだが、`git show 12d3384^:src/ui/tui/options.rs` から pure logic を復元可能。gpui-kit 0.12.0 は Windows でビルド・起動可能 (検証済み 2026-12-03)。

## Goals / Non-Goals

**Goals:**
- 引数なし + TTY 起動時に GPUI ウィンドウで Options ページを表示し、bootstrap 完了まで待つ。
- 既存の CLI/ASCII ルート (`run_legacy`) とドメイン層 (`core`/`startup`/`video`/`infra`) を一切変更しない。
- tokio ↔ GPUI の橋渡し (watch + mpsc) を Phase 1 で確立し、後続 change が再利用できるようにする。

**Non-Goals:**
- 6 画面フルの接続 (Logo/Result/OutputDirectory/Urls/Run) は後続 change。
- Windows subsystem / AllocConsole の release polish は後続 change。
- コースティクス背景やピクセルアート ロゴの再現は後続 change。
- `ui::Output` の ASCII 契約の変更 (CLI ルートは不変)。

## Decisions

### D1: 起動モード分岐の位置

`main.rs` で `cli::Args::parse()` の後に分岐する。workspace discovery と state load は共通 (sync) で実行し、GUI/CLI で共有する。

- 代替案: `app::run()` 内で分岐 → `app::run()` が async なので GUI 側 (sync main thread) と噛み合わない。`main.rs` 分岐が自然。

### D2: tokio runtime の所有

GUI モードでは `tokio::runtime::Runtime::new()` を background ではなく **main thread で作成** し、`Handle` を `GuiView` に `Arc` で渡す。Runtime 自体は `Box::leak` で program lifetime を確保 (Phase 1)。後続 change で view に `Arc<Runtime>` を持たせて drop 可能にする。

- 理由: GPUI の `application().run()` は main thread を占有するため、tokio runtime はそれより前に作成する必要がある。`Handle` は Send+Sync なので view に渡せる。
- 代替案: background thread で runtime を動かす → Handle の利用は同じだが、thread 管理が増える。Phase 1 では main thread 作成がシンプル。

### D3: ProgressState の GUI 反映

`watch::Receiver<ProgressState>` を `GuiView` が保持し、GPUI の `cx.spawn` で `rx.changed().await` をループ。変化時に `view.update(cx, |v, cx| { v.state = rx.borrow().clone(); cx.notify(); })` で再描画。

- 理由: 既存の watch channel をそのまま再利用。CLI ルートと同一のイベント経路。
- リスク: GPUI executor が watch future を正しく poll できるかは Phase 1 の spike で検証。失敗時は `cx.spawn` 内で `rx.has_changed()` を polling (50ms sleep) にフォールバック。

### D4: yt-dlp ログの GUI 反映

`LineSink` 実装 (`GuiLineSink`) は `std::sync::mpsc::Sender<(String, bool)>` を保持。`process::run_ytdlp` が sync に呼ぶため sync channel で十分。GUI 側は `cx.spawn` で `rx.try_recv()` を drain して `view.logs` に append + `cx.notify()`。

### D5: Options ページのコンポーネント構成

gpui-kit 0.12 の `component` を使用:
- ベースエリア: `Input` (multi-line) + `Button` x4
- プリセットポップアップ: `Scrollable` + 行コンポーネント (title + desc + Button)
- テンプレートポップアップ: 仮想スクロール (`Scrollable` + 手動 windowing) — gpui-kit に virtual list が無ければ自前で viewport 計算

`parse_help` / `OptionsState` / insert logic は `src/ui/tui/options.rs` から `src/ui/gui/options.rs` へ copy + import path 修正。pure function なのでテストも移植可能。

### D6: bootstrap 待機

GUI モードでも `startup::run(&tx, workspace, state, client)` を tokio runtime 上で spawn。完了まで Options ページの 戻る/次へ ボタンを無効化 (spec 要件)。完了後 `tx` を drop して render 経路を閉じる (CLI と同じ)。

### D7: モジュール配置

```
src/
├── main.rs              # mode split
├── app.rs               # run_cli (rename run_legacy) + run_gui
└── ui/
    ├── mod.rs           # 既存 (Output, result_label, strip_ansi)
    └── gui/
        ├── mod.rs       # GuiView, GuiLineSink, entry fn
        └── options.rs   # OptionsState (reuse), render, handlers
```

## Risks / Trade-offs

- [GPUI executor が watch future を poll できない] → D3 の polling フォールバック。
- [gpui-kit の virtual list 不在] → 手動 windowing (viewport ±2 バッファ)。HTML モックアップと同一ロジック。
- [tokio Runtime の leak] → Phase 1 では許容。後続 change で `Arc<Runtime>` に移行。
- [Windows console 窓] → Phase 1 では console subsystem のまま。release polish は後続 change。
- [ビルド時間 +2〜3 分] → CI なし (ユーザー判断)。ローカルのみ。

## Migration Plan

1. `Cargo.toml` に `gpui-kit = "0.12"` 追加、`cargo build` で toolchain 確認。
2. `src/ui/gui/` モジュール作成 (最小: 空ウィンドウ)。
3. `main.rs` mode split + `app::run_gui` (bootstrap のみ)。
4. watch bridge + LineSink bridge の spike (ProgressState 表示 + ログ append)。
5. Options ページ実装 (base area + 2 popups)。
6. 旧 tui/options.rs の pure logic 移植 + unit test。
7. `cargo test` / `cargo clippy` / `cargo fmt` ゲート。

ロールバック: `git revert` で `Cargo.toml` と `src/` の変更を戻す。ドメイン層は不変なので影響なし。

## Open Questions

なし (スコープ・CLI 共存・コースティクスは proposal で確定済み)。