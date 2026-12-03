# Spec Delta

## MODIFIED Requirements

### Requirement: ナビゲーション

Options ページは、→ ボタンで次画面へ進まなければならない (SHALL)。bootstrap が未完了の間はボタンを無効化しなければならない (SHALL)。Options ページには戻るボタンを表示してはならない (SHALL NOT)。Options ページには "再チェック" ボタンを表示しなければならない (SHALL)。Execution ページには戻るボタンを表示してはならない (SHALL NOT)。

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

## ADDED Requirements

### Requirement: bootstrap 再実行防止

Bootstrap は一度だけ実行されなければならない (SHALL)。画面遷移で Bootstrap コンポーネントが再マウントされても、bootstrap は再実行してはならない (SHALL NOT)。再実行は "再チェック" ボタンでのみ行う (SHALL)。

#### Scenario: 初回実行
- **WHEN** Bootstrap ページが初回表示される
- **THEN** bootstrap が実行される

#### Scenario: 画面遷移後
- **WHEN** Bootstrap ページから Options に遷移し、再度 Bootstrap に戻る
- **THEN** bootstrap は再実行されない

#### Scenario: 再チェック
- **WHEN** "再チェック" ボタンを押す
- **THEN** bootstrap が再実行される

### Requirement: Execution 画面のコマンド画面に戻る

Execution ページの "最初に戻る" ボタンは、コマンド画面（Run 画面）に戻らなければならない (SHALL)。

#### Scenario: コマンド画面に戻る
- **WHEN** "コマンド画面に戻る" ボタンを押す
- **THEN** Run 画面に遷移する
" path">
D:\mycode\takumi-vid-dl\openspec\changes\gui-stability-and-ux-fix\specs\gui-wizard\spec.md