# Design

## Context

See `proposal.md` - Why. 現在は 2 つの target ディレクトリ (`target/` と `src-tauri/target/`) が存在し、ビルド成果物が分散している。

## Goals / Non-Goals

**Goals:**
- Cargo workspace を導入し、単一の `target/` ディレクトリでビルドする。
- `cargo build` で全 member をビルドする。

**Non-Goals:**
- Rust/JS コードの変更 (tooling のみ)。

## Decisions

### D1: workspace 構成

ルート `Cargo.toml` に `[workspace]` を追加:

```toml
[workspace]
members = [".", "src-tauri"]
resolver = "2"
```

`src-tauri/Cargo.toml` の `takumi-vid-dl = { path = ".." }` は workspace 内の path 依存として機能する。

### D2: default-run

workspace の default-run を `takumi-vid-dl-gui` に設定し、`cargo run` で Tauri バイナリが起動するようにする。

### D3: package.json scripts

```json
{
  "dev": "npm run tauri:dev",
  "build": "cargo build",
  "tauri:dev": "npx tauri dev",
  "tauri:build": "npx tauri build"
}
```

`cargo build` が workspace 全体をビルドし、`target/` に成果物が生成される。

## Risks / Trade-offs

- [workspace の target 共有] → src-tauri のビルド成果物が `target/debug/` に生成される。Tauri の `frontendDist` パスが変わる可能性がある (要確認)。
- [tauri-build の互換性] → tauri-build が workspace 内で正常に動作するか確認が必要。

## Open Questions

なし。