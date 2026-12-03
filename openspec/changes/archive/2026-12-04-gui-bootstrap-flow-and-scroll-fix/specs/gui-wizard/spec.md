# Spec Delta

## MODIFIED Requirements

### Requirement: ナビゲーション

Options ページは、→ ボタンで次画面へ進まなければならない (SHALL)。bootstrap が未完了の間はボタンを無効化しなければならない (SHALL)。Options ページには戻るボタンを表示してはならない (SHALL NOT)。Options ページには "再チェック" ボタンを表示してはならない (SHALL NOT)。Execution ページには戻るボタンを表示してはならない (SHALL NOT)。

#### Scenario: 戻る
- **WHEN** ← ボタンを押す
- **THEN** 前画面へ遷移する

#### Scenario: 次へ
- **WHEN** → ボタンを押す
- **THEN** 次画面へ遷移する

#### Scenario: bootstrap 未完了
- **WHEN** bootstrap が未完了である
- **THEN** 戻る/次へボタンは無効化される

#### Scenario: Execution 画面にバックボタンなし
- **WHEN** Execution ページが表示される
- **THEN** 戻るボタンは表示されない

#### Scenario: 再チェック
- **WHEN** "再チェック" ボタンを押す
- **THEN** Bootstrap 画面に遷移し、bootstrap が再実行される

### Requirement: Execution 画面のコマンド画面に戻る

Execution ページの "最初に戻る" ボタンは、コマンド画面（Options 画面）に戻らなければならない (SHALL)。

#### Scenario: コマンド画面に戻る
- **WHEN** "コマンド画面に戻る" ボタンを押す
- **THEN** Options 画面に遷移する

### Requirement: Bootstrap 画面の SPA 化

Bootstrap ページは画面内に全て収まり、ページ全体のスクロールが発生してはならない (SHALL NOT)。

#### Scenario: 画面内収容
- **WHEN** Bootstrap ページが表示される
- **THEN** ページ全体のスクロールバーは表示されない

## ADDED Requirements

### Requirement: Bootstrap の次へボタン

Bootstrap ページには "次へ" ボタンを表示しなければならない (SHALL)。bootstrap が完了するまでボタンを無効化しなければならない (SHALL)。自動遷移は行わない (SHALL NOT)。

#### Scenario: 次へボタン表示
- **WHEN** Bootstrap ページが表示される
- **THEN** "次へ" ボタンが表示される

#### Scenario: bootstrap 未完了
- **WHEN** bootstrap が未完了である
- **THEN** "次へ" ボタンは無効化される

#### Scenario: 次へ遷移
- **WHEN** bootstrap が完了し、"次へ" ボタンを押す
- **THEN** Options 画面に遷移する

### Requirement: Bootstrap の演出削除

Bootstrap ページには confetti、fade-in、staggered animation 等の演出を表示してはならない (SHALL NOT)。

#### Scenario: 演出なし
- **WHEN** Bootstrap ページが表示される
- **THEN** confetti、fade-in、staggered animation は表示されない
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-bootstrap-flow-and-scroll-fix\specs\gui-wizard\spec.md