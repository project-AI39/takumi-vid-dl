# Proposal

## Why

`npm` と `cargo` が混在し、`npm run tauri:dev` だけでは Vite dev server が自動起動しない (beforeDevCommand が不安定)。開発者が「どのコマンドを叩けば動くか」を把握しにくい。ビルド/実行フローを統一し、単一コマンドで開発環境が立ち上がるようにする。

## What Changes

- `src-tauri/tauri.conf.json` の `beforeDevCommand` を安定化し、`npm run tauri:dev` 一発で Vite + Tauri が起動するようにする。
- ルート `package.json` の scripts を整理し、`dev` / `build` / `tauri:dev` / `tauri:build` の 4 つに集約する。
- `README.md` に「開発」「ビルド」「実行」の 3 セクションを明記する。
- `.gitignore` を整理し、各サブディレクトリの ignore が適切に機能することを確認する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure tooling, skip_specs: true)。

## Impact

- Affected code: `src-tauri/tauri.conf.json`, `package.json`, `README.md`, `.gitignore`。
- Unchanged: Rust コア、frontend/、src-tauri/src/。
- Risk: beforeDevCommand の cwd 問題 (以前 `archive\frontend` を参照した) を解決する必要がある。