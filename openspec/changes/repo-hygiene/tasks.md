# Tasks

前提: `layout-normalization` が archive 済みで、spec 5件 / 32 requirements、unit 94件、active change 0 を基準とする。製品コード・spec・テストは変更しない。

## 1. tracked な不要ファイルを削除する

- [x] 1.1 `openspec/changes/archive/2026-11-28-*/README.md` の scaffold 説明ファイル6件を削除する。verify: 各 change の `proposal.md` に同じ説明が残っていること
- [x] 1.2 `archive/README.md`（0 bytes）と `archive/src-tauri/2`（npm audit 出力）を削除する。verify: git status で2件の削除が表示されること
- [x] 1.3 `.gitignore` から `新しいフォルダー/` の行を削除する。verify: そのディレクトリがリポジトリ内に存在しないことを再確認すること
- [x] 1.4 削除対象への参照が残っていないことを確認する。verify: `src/` / `README.md` / `Cargo.toml` / openspec 設定に削除パスへの参照0件であること — PASS（参照0 / proposal 6件は保持）
- [x] 1.5 S1 ゲートを実行し、結果を task 行へ追記する。verify: `cargo fmt --check` / `cargo build` / `cargo test` / `openspec validate --all --strict` が pass すること — PASS（94 unit / fmt 0 / warning 0 / validate 6件）

## 2. ローカルの不要物を削除し監査する

- [x] 2.1 `src/bootstrap/` / `src/progress/` / `src/core/progress/` の空ディレクトリ3つを削除する。verify: `src/` 配下に空ディレクトリが0件であること
- [x] 2.2 `archive/src-tauri/yt-dlp/yt-dlp.exe`（ignored、18MB）を削除する。verify: `git status` に影響が出ず、約18MBの領域が解放されること
- [x] 2.3 構成監査を行う。verify: `openspec list --specs` が5件、`openspec validate --all --strict` が5件 pass、`cargo test` が unit 94件 pass、削除対象の参照0件であること — PASS（spec 5件 / validate 6件＝5 spec+1 change / unit 94 / 参照0 / 空ディレクトリ0 / 18MB 削除）
- [x] 2.4 最終ゲートを通し、結果を task 行へ追記する。verify: `cargo fmt --check` exit 0 / `cargo build` warning 0 / `cargo test` unit 94件 / 非TTY の ANSI・bareCR なし / 引数なし起動の比較行一致 / 実 TTY の表示がユーザー確認で従来どおり — PASS（fmt 0 / warning 0 / unit 94 / ANSI・bareCR なし / 比較行一致 / TTY ユーザー確認）
