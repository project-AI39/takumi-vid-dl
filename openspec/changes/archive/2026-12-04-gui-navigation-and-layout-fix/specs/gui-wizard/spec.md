# Spec Delta

## MODIFIED Requirements

### Requirement: ナビゲーション

Options ページは、← ボタンで前画面へ戻り、→ ボタンで次画面へ進まなければならない (SHALL)。bootstrap が未完了の間はボタンを無効化しなければならない (SHALL)。Execution ページには戻るボタンを表示してはならない (SHALL NOT)。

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

## ADDED Requirements

### Requirement: Run 画面の state 保持

Run ページの URL 入力と出力フォルダは、画面遷移後も保持されなければならない (SHALL)。戻る/進むで Run ページに戻ったとき、入力内容は維持されなければならない (SHALL)。

#### Scenario: state 保持
- **WHEN** Run ページから Options に戻り、再度 Run に進む
- **THEN** URL 入力と出力フォルダは維持される

### Requirement: Bootstrap 画面の SPA 化

Bootstrap ページは画面内に全て収まり、ページ全体のスクロールが発生してはならない (SHALL NOT)。内部の ScrollArea で個別にスクロール可能にしなければならない (SHALL)。

#### Scenario: 画面内収容
- **WHEN** Bootstrap ページが表示される
- **THEN** ページ全体のスクロールバーは表示されない

### Requirement: Execution 画面のスクロール操作

Execution ページの "最初に戻る" ボタンは、ログの先頭にスクロールしなければならない (SHALL)。

#### Scenario: 先頭に戻る
- **WHEN** "最初に戻る" ボタンを押す
- **THEN** ログの先頭にスクロールする
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-navigation-and-layout-fix\specs\gui-wizard\spec.md