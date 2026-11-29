# tui-wizard Specification

## Purpose

引数なしで TTY から起動したときに表示する対話型フル画面 UI の契約。仮画面の順序と操作、および terminal 状態の復元を規定する。

## Requirements

### Requirement: 引数なし TTY でのフル画面起動

引数がなく、かつ stdout が端末である場合、システムは alternate screen と raw mode を使うフル画面 UI を起動しなければならない（SHALL）。引数がある場合と stdout が端末でない場合はフル画面 UI を起動してはならない（SHALL NOT）。

#### Scenario: TTY での起動

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** alternate screen へ切り替わり、フル画面 UI が表示される

#### Scenario: 引数ありでの起動

- **WHEN** yt-dlp の引数を付けて起動する
- **THEN** フル画面 UI は表示されず、既存の pass-through 実行が行われる

#### Scenario: 非 TTY での起動

- **WHEN** stdout がパイプまたはリダイレクト先である
- **THEN** フル画面 UI は表示されず、既存の行出力が行われる

### Requirement: bootstrap の継続実行

引数なしでフル画面 UI を起動する場合も、システムは bootstrap とバージョン確認を実行しなければならない（SHALL）。失敗した場合は非ゼロで終了しなければならない（SHALL）。

#### Scenario: 成功時の起動

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** フル画面 UI が起動し、CLI は成功状態を保持する

#### Scenario: 失敗時の起動

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 端末状態が復元され、CLI は非ゼロで終了する

### Requirement: 端末状態の復元

システムは alternate screen、raw mode、mouse capture を RAII で管理し、正常終了・エラー終了・中断のいずれでも元の端末状態へ復元しなければならない（SHALL）。シェルプロンプトを消去または上書きしてはならない（SHALL NOT）。

#### Scenario: 正常終了

- **WHEN** 利用者が q または終了ボタンで終了する
- **THEN** alternate screen が閉じられ、シェルプロンプトがそのまま表示される

#### Scenario: エラー終了

- **WHEN** 起動中または描画中に回復不能なエラーが起きる
- **THEN** 端末状態が復元されてからエラーが報告される

#### Scenario: 中断

- **WHEN** フル画面 UI の表示中に Ctrl-C が送られる
- **THEN** 端末状態が復元されてからプロセスが終了する

### Requirement: 仮画面の順序表示

システムは `LOGO`、`RESULT`、`OPTIONS`、`OUTPUT DIRECTORY`、`URLs`、`RUN` の6画面をこの順で表示しなければならない（SHALL）。各画面はタイトル・枠・操作ヒントだけの仮画面とし、実データや設定値を表示してはならない（SHALL NOT）。

#### Scenario: 初期画面

- **WHEN** フル画面 UI が起動する
- **THEN** `LOGO` 画面が最初に表示される

#### Scenario: 画面の進行

- **WHEN** 利用者が決定操作を繰り返す
- **THEN** `LOGO` から `RUN` まで定義順に画面が切り替わる

#### Scenario: 仮画面の内容

- **WHEN** いずれかの画面が表示される
- **THEN** タイトルと枠と操作ヒントだけが表示され、設定値やダウンロード結果は表示されない

### Requirement: キーとマウスによる画面操作

システムは Enter で次の画面へ、Esc で前の画面へ、q で終了しなければならない（SHALL）。画面内の操作ヒントはマウスクリックでも操作できなければならない（SHALL）。先頭画面より前、末尾画面より後へは進んではならない（SHALL NOT）。

#### Scenario: 次の画面へ進む

- **WHEN** 先頭でない画面で Enter を押す
- **THEN** 次の画面が表示される

#### Scenario: 前の画面へ戻る

- **WHEN** 先頭でない画面で Esc を押す
- **THEN** 前の画面が表示される

#### Scenario: 画面境界

- **WHEN** 先頭画面で Esc、または末尾画面で Enter を押す
- **THEN** 画面は切り替わらず、現在の画面が維持される

#### Scenario: マウス操作

- **WHEN** 操作ヒントの「次へ」「戻る」「終了」をクリックする
- **THEN** 対応するキー操作と同じ画面遷移または終了が行われる
