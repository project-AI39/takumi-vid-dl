# Design

## Context

See `proposal.md` - Why. `npm run tauri:dev` が beforeDevCommand で Vite を起動しようとするが、cwd が src-tauri/ になり `archive\frontend` を参照して失敗する。現在は beforeDevCommand を null にして手動で Vite を起動する必要がある。

## Goals / Non-Goals

**Goals:**
- `npm run tauri:dev` 一発で Vite dev server + Tauri が起動する。
- README にビルド/実行手順を明記する。

**Non-Goals:**
- Rust/JS コードの変更 (tooling のみ)。

## Decisions

### D1: beforeDevCommand の修正

`src-tauri/tauri.conf.json` の `beforeDevCommand` を `npm --prefix ..\frontend run dev` に設定。Tauri は beforeDevCommand を src-tauri/ から実行するため、`..\frontend` でプロジェクトルートの frontend/ を参照。

- 代替案: `cmd /c cd .. && npm --prefix frontend run dev` → 以前失敗した (cwd が archive/ になった)。`npm --prefix ..\frontend` がより確実。

### D2: README の更新

ビルド/実行手順を 3 セクションに整理:
- 開発: `npm run tauri:dev` (Vite + Tauri が同時起動)
- ビルド: `npm run tauri:build` (release バイナリ)
- CLI モード: `npm run tauri:dev` で起動したバイナリに `--version` 等の引数を渡す

## Risks / Trade-offs

- [beforeDevCommand の cwd] → Tauri のバージョンによって cwd が異なる可能性。`npm --prefix` で絶対パス指定が安全。

## Open Questions

なし。