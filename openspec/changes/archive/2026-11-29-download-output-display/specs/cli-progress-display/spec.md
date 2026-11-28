# Spec Delta

## ADDED Requirements

### Requirement: ダウンロード表示セクションの追加

システムは bootstrap の Summary が確定した後に、Command / Download / Result の3セクションを同じパネル意匠でこの順に追加しなければならない（SHALL）。追加は書き足しのみとし、既に描画した行を再描画・上書きしてはならない（SHALL NOT）。端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は使ってはならない（SHALL NOT）。bootstrap の8段階集合と Summary の内容は変更してはならない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** 確定した Summary の直下に Command セクションが追加され、続いて Download と Result が表示される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** Download セクションの末尾にその行が追加され、それより上の行は動かない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap パネルと既に出力した Download の行は再描画されない

#### Scenario: 端末モードの不変

- **WHEN** ダウンロード表示が行われる
- **THEN** raw mode、alternate screen、全画面クリアは使われず、実行開始行とシェルプロンプトは保持される

#### Scenario: bootstrap 段階集合の不変

- **WHEN** ダウンロードセクションが表示される
- **THEN** Progress の段階は bootstrap の8つのままで、Summary の分母も8のままである

#### Scenario: 非 TTY でのセクション表現

- **WHEN** 標準出力が端末ではない
- **THEN** パネルは出さず、Command / Download / Result が通常行として順に出力される
