# Spec Delta

## MODIFIED Requirements

### Requirement: コンパクトな進捗画面

システムは起動処理中、1つの Ratatui パネルにバナー、`Progress` / `Result` / `Summary` を表示しなければならない（SHALL）。パネルは白い二重線枠とセクション区切りを持ち、幅 144 文字とターミナルに依存しない独自背景色でカード状に表示しなければならない（SHALL）。全画面描画、raw mode、alternate screen、`Terminal::clear()`、全画面クリアは使ってはならない（SHALL NOT）。パーセント表示は bootstrap の進捗表示に限り禁止し、ダウンロード行のパーセントは `Download` エリアに表示してよい（SHALL NOT / SHALL）。

#### Scenario: 起動直後の表示

- **WHEN** CLI を引数なしで起動する
- **THEN** 実行開始行は残ったまま、その下にバナーと `Progress` セクションを持つパネルが表示される

#### Scenario: バナー

- **WHEN** CLI を起動する
- **THEN** パネル上部にブランド名・タグライン・バージョンが表示される

#### Scenario: 取得中の表示

- **WHEN** runtime ZIP の取得が始まる
- **THEN** 該当段階に braille スピナーが表示され、完了まで作業中を示す

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** パネルを出さず、段階行と結果だけを出力する

### Requirement: 取得中の継続的な更新

システムは現在の進捗状態を共有し、bootstrap の段階については状態変化とスピナーフレーム以外でパネルを再描画してはならない（SHALL NOT）。`Download` エリアは yt-dlp の行が届くたびに再描画してよい（SHALL）。段階の順序は単一の順序管理者が保持し、同期処理は描画を止めない境界で実行しなければならない（SHALL）。bootstrap のバイト進捗とパーセントは表示してはならない（SHALL NOT）。`Result` と `Summary` は bootstrap 完了時に一度だけ状態へ公開しなければならない（SHALL）。

#### Scenario: 大きな ZIP の取得

- **WHEN** runtime ZIP の取得が続く
- **THEN** 該当段階のスピナーが回転し続け、取得完了時に状態が完了へ変わる

#### Scenario: 同じ表示値の progress

- **WHEN** 同一段階で同一の状態更新が複数回届く
- **THEN** パネルの段階状態は再描画されず、スピナーのみが更新される

#### Scenario: 表示内容の変化

- **WHEN** 新しい段階の実行が始まる
- **THEN** パネル内の該当段階が実行中に変わり、スピナーがその段階へ移る

#### Scenario: イベント待ち

- **WHEN** 新しい状態更新も完了も届かない
- **THEN** パネルの段階状態は変わらず、スピナーのみが継続する

#### Scenario: 同期処理中のスピナー

- **WHEN** ZIP のハッシュ計算・展開・ファイルコピー・バージョン確認のような同期処理が走る
- **THEN** UI は独立した task でスピナーを継続し、処理完了まで表示が凍らない

#### Scenario: 完了時の最終 Progress

- **WHEN** ダウンロードが完了する
- **THEN** 該当段階が成功状態へ変わり、スピナーが確定記号へ置き換わる

#### Scenario: タスク完了時の残イベント

- **WHEN** タスク完了と未反映の状態更新が同時に存在する
- **THEN** 最新の状態を描画してからパネルを確定し、最後の段階結果が欠けない

### Requirement: ダウンロード表示セクションの追加

システムは bootstrap の `Summary` に続けて、同じ Ratatui パネル内に `Command` / `Download` / `Download Result` をこの順で追加しなければならない（SHALL）。`Download` は行の増加に応じて最大10描画行まで伸び、古い行から捨てる。`Download Result` は stderr 行を警告／エラーとして最大10描画行まで色付きで蓄積し、最後にラベルを置く。切り詰め、端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は禁止し（SHALL NOT）、bootstrap の `Progress` / `Result` / `Summary` は変更しない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** 同じパネルの Summary 直下に Command セクションが追加され、続いて Download と Download Result が表示される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** Download の末尾10描画行が更新され、折り返しを合わせて古い描画行から捨てられる

#### Scenario: 長い行の折り返し

- **WHEN** yt-dlp の行が本文幅を超える
- **THEN** 複数行に折り返されて全文が表示され、`…` による切り詰めは行われない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap の Progress / Result / Summary は再描画されず、Download エリアのみが更新される

#### Scenario: 端末モードの不変

- **WHEN** ダウンロード表示が行われる
- **THEN** raw mode、alternate screen、全画面クリアは使われず、実行開始行とシェルプロンプトは保持される

#### Scenario: bootstrap 段階集合の不変

- **WHEN** ダウンロードセクションが表示される
- **THEN** Progress の段階は bootstrap の8つのままで、Summary の分母も8のままである

#### Scenario: 非 TTY でのセクション表現

- **WHEN** 標準出力が端末ではない
- **THEN** パネルは出さず、Command / Download の全行 / Download Result が通常行として順に出力される

#### Scenario: 警告とエラーの蓄積

- **WHEN** stderr 行が届く
- **THEN** Download Result に古い順で最大10描画行まで追加され、Error は赤、Warning は黄で表示され、最後に状態マーク付きの最終ラベルが残る
