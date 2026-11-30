# Spec Delta

## ADDED Requirements

### Requirement: ダッシュボードのバナーとフッター

引数を付けて起動した場合、システムは 80 文字の `=` で上下を囲むバナーを表示しなければならない（SHALL）。バナーにはブランド名、バージョン、`mode: cli`、起動時刻を含めなければならない（SHALL）。処理の最後には同じ 80 文字の `=` でフッターを表示しなければならない（SHALL）。

#### Scenario: バナー

- **WHEN** 引数を付けて CLI を起動する
- **THEN** 80 文字の `=` 行、ブランド名・バージョン・モード・起動時刻を含む行、80 文字の `=` 行が順に出力される

#### Scenario: フッター

- **WHEN** 処理が完了する
- **THEN** 80 文字の `=` 行が最終行として出力される

## MODIFIED Requirements

### Requirement: コンパクトな進捗画面

引数を付けて起動した場合、システムは TTY の有無にかかわらず追記行のみの表示を行わなければならない（SHALL）。表示は ASCII 文字で構成し、`+--- [ NAME ] ---...` 形式のセクション見出し、`CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグ付き行、Runtime の値、ダウンロード結果をこの順に出力しなければならない（SHALL）。全画面描画、raw mode、alternate screen、`Terminal::clear()`、全画面クリア、ANSI エスケープ、カーソル移動、罫線文字、特殊グリフ、スピナーは使ってはならない（SHALL NOT）。bootstrap のバイト進捗とパーセントは表示してはならない（SHALL NOT）。ダウンロード行のパーセントは yt-dlp の出力として表示してよい（SHALL）。引数なしで stdout が端末の場合はこの表示を行わず、`tui-wizard` のフル画面 UI を使用しなければならない（SHALL）。

#### Scenario: 起動直後の表示

- **WHEN** 引数を付けて CLI を起動する
- **THEN** 実行開始行は残ったまま、その下にバナーと `PREFLIGHT` セクションが順に追記される

#### Scenario: バナー

- **WHEN** 引数を付けて CLI を起動する
- **THEN** バナーにブランド名・バージョン・モード・起動時刻が表示される

#### Scenario: 取得中の表示

- **WHEN** いずれかの段階が確定する
- **THEN** `CHK` タグ付きの行が1行追加され、スピナーや再描画は行われない

#### Scenario: 非 TTY 環境

- **WHEN** 標準出力が端末ではない環境で起動する
- **THEN** 同じ追記行が出力され、ANSI エスケープやカーソル移動は含まれない

#### Scenario: フル画面 UI への切り替え

- **WHEN** 引数なしで stdout が端末の状態で起動する
- **THEN** この追記行表示は行われず、フル画面 UI が表示される

### Requirement: ASCII の表示とレイアウト

アプリ側が生成する出力行は ASCII 文字だけで構成しなければならない（SHALL）。セクション見出しは `+--- [ NAME ] ` と `-` の反復で 80 文字に揃えなければならない（SHALL）。`CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグと `|` で列を揃えなければならない（SHALL）。Runtime 行はドットリーダーでラベルと値を整列させなければならない（SHALL）。`[ OK ]` / `[ ERROR ]` は右揃えで揃えなければならない（SHALL）。ANSI エスケープ、カーソル移動、罫線文字、特殊グリフ、スピナーは使ってはならない（SHALL NOT）。

#### Scenario: ASCII のみの行

- **WHEN** 引数を付けて CLI を起動する
- **THEN** アプリ側が出力する行には ASCII 以外の文字と ANSI エスケープが含まれない

#### Scenario: ASCII の枠と見出し

- **WHEN** 引数を付けて CLI を起動する
- **THEN** `+--- [ PREFLIGHT ] ---...` 形式の見出しと `CHK` / `ENV` / `CMD` / `LOG` / `RES` のタグ付き行が出力される

#### Scenario: 整列とメーター

- **WHEN** bootstrap が完了する
- **THEN** Runtime 行がドットリーダーで整列し、RESULT 行に `[ OK ]` / `[ ERROR ]` が右揃えで表示される

#### Scenario: 結果ラベル

- **WHEN** yt-dlp が警告のみで成功する、または非ゼロで終了する
- **THEN** RESULT 行に `OK` / `WARN` / `ERROR` の ASCII ラベルが表示される

### Requirement: ダウンロード表示セクションの追加

システムは bootstrap の最終行に続けて、`COMMAND` / `LOG` / `RESULT` の順で ASCII 追記行を出力しなければならない（SHALL）。`LOG` は yt-dlp の行を解析せず到着順にすべて出力し、`LOG  | ` prefix を付けて字下げしなければならない（SHALL）。`RESULT` は `RES` 行で status と finished 時刻を表示しなければならない（SHALL）。再描画、端末モード変更、全画面描画、alternate screen、`Terminal::clear()` は禁止し（SHALL NOT）、bootstrap の段階行・Runtime 行は変更しない（SHALL NOT）。yt-dlp の出力行は UTF-8 のまま変更してはならない（SHALL NOT）。

#### Scenario: Summary の後ろへの追加

- **WHEN** bootstrap が成功してダウンロードが始まる
- **THEN** RESULT 行の直後に `-- yt-dlp --` 見出しとコマンド行、続いてログ行と状態行が出力される

#### Scenario: 行の到着ごとの書き足し

- **WHEN** yt-dlp の行が1行届く
- **THEN** `LOG  | ` prefix 付きで1行追加され、既存の行は上書きされない

#### Scenario: 長い行の折り返し

- **WHEN** yt-dlp の行が長い
- **THEN** 折り返さず1行として出力され、`…` による切り詰めは行われない

#### Scenario: 再描画の禁止

- **WHEN** 新しい行が追加される
- **THEN** bootstrap の段階行・Runtime 行は再出力されない

#### Scenario: 端末モードの不変

- **WHEN** ダウンロード表示が行われる
- **THEN** raw mode、alternate screen、全画面クリアは使われず、実行開始行とシェルプロンプトは保持される

#### Scenario: bootstrap 段階集合の不変

- **WHEN** ダウンロードセクションが表示される
- **THEN** Bootstrap の段階は bootstrap の8つのままである

#### Scenario: 非 TTY でのセクション表現

- **WHEN** 標準出力が端末ではない
- **THEN** 同じ順序でコマンド行・ログ行・状態行が通常行として出力される

#### Scenario: 警告とエラーの蓄積

- **WHEN** stderr 行が届く
- **THEN** `LOG  | ` prefix 付きで到着順に出力され、最後に ASCII の最終ラベルが残る

### Requirement: 非 TTY の状態駆動出力

標準出力が端末ではない場合も、システムは TTY と同じダッシュボード表示を出力しなければならない（SHALL）。Ratatui パネル、ANSI エスケープ、カーソル移動、スピナーは使ってはならない（SHALL NOT）。

#### Scenario: 段階の完了行

- **WHEN** 段階が成功状態へ遷移する
- **THEN** `CHK` タグ付きの完了行が1行出力される

#### Scenario: 段階の失敗行

- **WHEN** 段階が失敗状態へ遷移する
- **THEN** `CHK` タグ付きの失敗行が1行出力される

#### Scenario: 未実行段階の行

- **WHEN** 段階が未実行（halt）の状態である
- **THEN** その段階の行は出力されない

#### Scenario: 失敗時の最終結果

- **WHEN** エラーが発生して完了状態が公開される
- **THEN** 取得済みの Runtime 行だけが改行付きで出力される

#### Scenario: 最終結果

- **WHEN** 完了状態が公開される
- **THEN** Runtime 行が改行付きで出力され、ANSI エスケープと bare CR は含まれない
