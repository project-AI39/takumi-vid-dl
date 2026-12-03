# Spec Delta

## MODIFIED Requirements

### Requirement: Bootstrap 画面の SPA 化

Bootstrap ページは画面内に全て収まり、ページ全体のスクロールが発生してはならない (SHALL NOT)。"次へ" ボタンは常に画面内に表示されなければならない (SHALL)。

#### Scenario: 画面内収容
- **WHEN** Bootstrap ページが表示される
- **THEN** ページ全体のスクロールバーは表示されない

#### Scenario: 次へボタン表示
- **WHEN** Bootstrap ページが表示される
- **THEN** "次へ" ボタンが画面内に表示される
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-layout-fix\specs\gui-wizard\spec.md