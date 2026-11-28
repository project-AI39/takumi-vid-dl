# Tasks

## 1. delta spec の検証

- [x] 1.1 3つの delta spec（`runtime-staging` / `runtime-packaging` / `release-publishing`）の REMOVED requirement 名が main spec の全要件と一致することを確認する。verify: `openspec validate spec-inventory-trim --strict` が pass し、 Removal の数が 8 / 7 / 8 であること — PASS（8/8/7/7/8/8、extra 0 / missing 0、validate pass）
- [x] 1.2 各 REMOVED requirement に Reason と Migration があり、Migration が対応する archive change を指していることを確認する。verify: 3ファイルすべてで `**Reason**` と `**Migration**` が不足していないこと — PASS（8+7+8 件すべてに Reason / Migration あり）

## 2. 影響範囲の確認

- [x] 2.1 削除対象が3 capability だけであることを確認する。verify: delta spec のパスが `openspec/changes/spec-inventory-trim/specs/` 配下の3ファイルだけであること — PASS（delta 3ファイルのみ）
- [x] 2.2 コードへの変更が無いことを確認する。verify: `git status` で `src/` と `tests/` に差分が無く、`cargo test` が 76 unit + 2 integration で pass すること — PASS（`src/` / `tests/` 差分 0、85 unit + 2 integration。85 は直前 change で増加した基準）

## Workflow follow-up

- レビュー後にこの change を archive し、delta を main spec へ反映する。
- archive 後に `openspec list --specs --json` が `cli-foundation` / `cli-progress-display` / `runtime-bootstrap` / `runtime-version-reporting` の4件だけを返し、`openspec validate --all --strict` が4件 pass することを確認する。
- 将来リリース作業を再度自動化する場合は、この削除を取り消さず新しい change で要件を定義する。
