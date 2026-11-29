# Spec Delta

## MODIFIED Requirements

### Requirement: コンパクトな進捗画面

引数を付けて起動した場合の TTY 表示では、システムは起動処理中、1つの Ratatui パネルにバナー、`Bootstrap` / `Runtime` / `Status` を表示しなければならない（SHALL）。パネルは白い二重線枠とセクション区切りを持ち、幅 144 文字とターミナルに依存しない独自背景色でカード状に表示しなければならない（SHALL）。このパネル表示では全画面描画、raw mode、alternate screen、`Terminal::clear()`、全画面クリアは使ってはならない（SHALL NOT）。パーセント表示は bootstrap の進捗表示に限り禁止し、ダウンロード行のパーセントは `yt-dlp Output` エリアに表示してよい（SHALL NOT / SHALL）。引数なしで stdout が端末の場合はこのパネルを表示せず、`tui-wizard` のフル画面 UI を使用しなければならない（SHALL）。

#### Scenario: 起動直後の表示

- **WHEN** 引数を付けて CLI を起動する
- **THEN** 実行開始行は残ったまま、その下にバナーと `Bootstrap` セクションを持つパネルが表示される

#### Scenario: バナー

- **WHEN** 引数を付けて CLI を起動する
- **THEN** パネル上部にブランド名・タグライン・バージョンが表示される

#### Scenario: 取得中の表示

- **WHEN** runtime ZIP の取得が始まる
- **THEN** 該当段階に braille スピナーが表示され、完了まで作業中を示す

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** パネルを出さず、段階行と結果だけを出力する

#### Scenario: フル画面 UI への切り替え

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** このパネルは表示されず、フル画面 UI が表示される

### Requirement: 終了時の端末復元

引数を付けて起動した場合の compact panel 表示では、システムは起動処理中に端末モードを変更してはならない（SHALL NOT）。完了時は最終状態を確認し、スピナーを確定記号へ置き換えてから、`Runtime` と `Status` を含む最終パネルを1回描画しなければならない（SHALL）。エラーが発生した場合も完了状態を公開し、UI を終了させなければならない（SHALL）。失敗時は fail-fast を維持し、後続段階を実行せずに一時成果物を削除しなければならない（SHALL）。最後の出力を改行で終わらせ、シェルプロンプトが出力と連結してはならない（SHALL NOT）。実行開始行とシェルプロンプトを消去または上書きしてはならない（SHALL NOT）。引数なし TTY のフル画面 UI では alternate screen と raw mode を使用し、終了時に端末状態を復元しなければならない（SHALL）。

#### Scenario: 完了状態の公開

- **WHEN** bootstrap 処理が成功または失敗で終える
- **THEN** 結果またはエラー理由と `finished` が同じ状態更新で公開される

#### Scenario: 正常終了後

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** スピナーは残らず、バナー・`Bootstrap`・`Runtime`・`Status` を含む確定パネルが表示される

#### Scenario: エラー終了後

- **WHEN** bootstrap の途中で回復不能なエラーが起きる
- **THEN** 失敗状態とエラー理由がパネルに表示され、UI は終了してプロンプトに戻る

#### Scenario: 失敗時のクリーンアップ

- **WHEN** ダウンロード済みの一時ファイルや展開ディレクトリが存在する状態で後続の段階が失敗する
- **THEN** それらの一時成果物が削除され、作業ディレクトリに残らない

#### Scenario: fail-fast の維持

- **WHEN** ある段階が失敗する
- **THEN** それ以降の段階は実行されず、失敗状態が確定して処理が終了する

#### Scenario: プロンプトの保持

- **WHEN** 実行が終了してシェルに戻る
- **THEN** 実行開始行とシェルプロンプトがそのまま表示される

#### Scenario: 余分な空白の除去

- **WHEN** パネル行が最終行より長い
- **THEN** パネルは確定表示へ上書きされ、行末に余分な空白や空行が残らない

#### Scenario: フル画面 UI 後の端末復元

- **WHEN** 引数なし TTY のフル画面 UI が終了する
- **THEN** alternate screen と raw mode が解除され、シェルプロンプトがそのまま表示される
