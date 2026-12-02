# Proposal

## Why

現在のビルド/実行コマンドが `npm run dev`, `npm run build`, `npm run tauri:dev`, `npm run tauri:build` と分散しており、開発者が「どのコマンドを叩けば動くか」を把握しにくい。ライブコーディング (HMR)、デバッグビルド、リリースビルドの 3 モードに整理する。

## What Changes

- `package.json` の scripts を 3 モードに整理する:
  - `dev`: ライブコーディング (Vite HMR + Tauri dev)
  - `build:debug`: デバッグビルド (cargo build + frontend build)
  - `build:release`: リリースビルド (cargo tauri build)
- README に 3 モードの使い方を明記する。
- `.gitignore` を確認し、ビルド成果物が適切に除外されていることを確認する。

## Capabilities

### New Capabilities

なし。

### Modified Capabilities

なし (pure tooling, skip_specs: true)。

## Impact

- Affected code: `package.json`, `README.md`。
- Unchanged: Rust コア、frontend/、src-tauri/。