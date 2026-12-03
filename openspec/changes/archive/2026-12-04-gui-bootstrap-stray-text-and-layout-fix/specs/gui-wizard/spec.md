# Spec Delta

## MODIFIED Requirements

### Requirement: Bootstrap 画面の SPA 化

Bootstrap ページは画面内に全て収まり、ページ全体のスクロールが発生してはならない (SHALL NOT)。ページに stray text（ファイルパス等）が表示されてはならない (SHALL NOT)。

#### Scenario: 画面内収容
- **WHEN** Bootstrap ページが表示される
- **THEN** ページ全体のスクロールバーは表示されない

#### Scenario: 次へボタン表示
- **WHEN** Bootstrap ページが表示される
- **THEN** "次へ" ボタンが画面内に表示される

#### Scenario: stray text なし
- **WHEN** Bootstrap ページが表示される
- **THEN** ファイルパス等の stray text は表示されない
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-stray-text-and-layout-fix\specs\gui-wizard\spec.md