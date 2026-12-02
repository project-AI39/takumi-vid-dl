# Design

## Context

See `proposal.md` - Why. 現在の package.json には `dev` / `build` / `tauri:dev` / `tauri:build` の 4 スクリプトがある。これを 3 モードに整理する。

## Goals / Non-Goals

**Goals:**
- `package.json` の scripts を 3 モード (dev / build:debug / build:release) に整理する。
- README に 3 モードの使い方を記載する。

**Non-Goals:**
- Rust/JS コードの変更 (tooling のみ)。

## Decisions

### D1: 3 モードの定義

| モード | コマンド | 説明 |
|---|---|---|
| ライブコーディング | `npm run dev` | Vite HMR + Tauri dev (HMR) |
| デバッグビルド | `npm run build:debug` | cargo build + npm build (debug) |
| リリースビルド | `npm run build:release` | cargo tauri build (release) |

### D2: package.json scripts

```json
{
  "dev": "npm run tauri:dev",
  "build:debug": "npm run build && cargo build --manifest-path src-tauri/Cargo.toml",
  "build:release": "npm run tauri:build",
  "tauri:dev": "npx tauri dev",
  "tauri:build": "npx tauri build",
  "build": "npm --prefix frontend run build"
}
```

### D3: README の更新

3 モードの使い方を README に追記する。

## Risks / Trade-offs

- [build:debug の複雑さ] → cargo build と npm build を && で連結。失敗時は途中で停止。

## Open Questions

なし。