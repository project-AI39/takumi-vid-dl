# Spec Delta

## ADDED Requirements

### Requirement: 結果画面のサマリ表示

bootstrap 完了後の結果画面には、ピクセルアート（4分割ブロック）で `READY` または `FAILED` を大きく表示しなければならない（SHALL）。成功時は緑系、失敗時は赤系の色を使用しなければならない（SHALL）。8段階のメーター、完了段階数、スキップ数、経過時間を表示しなければならない（SHALL）。失敗時はエラー理由を画面内に表示しなければならない（SHALL）。

#### Scenario: 成功時

- **WHEN** bootstrap とバージョン確認が成功する
- **THEN** 緑系の `READY` と完了段階数・スキップ数・経過時間が表示される

#### Scenario: 失敗時

- **WHEN** bootstrap のいずれかの段階が失敗する
- **THEN** 赤系の `FAILED` とエラー理由が表示される

### Requirement: 結果画面の段階表示

結果画面は bootstrap の8段階をすべて表示しなければならない（SHALL）。各段階に成功・スキップ・失敗・未実行の状態マークと、対応するバッジを表示しなければならない（SHALL）。失敗した段階は理由を表示しなければならない（SHALL）。

#### Scenario: 全段階の表示

- **WHEN** bootstrap が成功または失敗で終える
- **THEN** 8段階すべてが定義順に表示され、各段階に状態マークとバッジが付く

#### Scenario: スキップされた段階

- **WHEN** 最新のためダウンロード段階が実行されない
- **THEN** 該当段階にスキップのマークとバッジが表示される

#### Scenario: 失敗した段階

- **WHEN** ある段階が失敗する
- **THEN** 該当段階に失敗のマーク、バッジ、理由が表示される

### Requirement: 結果画面の Runtime 表示

結果画面は Platform / Runtime / Node.js / FFmpeg / ffprobe / yt-dlp の各値をラベル付きで全文表示しなければならない（SHALL）。パスとバージョンは省略せず折り返し、FFmpeg と ffprobe の値からは ` Copyright` 以降を省かなければならない（SHALL）。取得済みの値だけを表示しなければならない（SHALL）。

#### Scenario: 取得済みの値

- **WHEN** bootstrap が成功する
- **THEN** 6つのラベルと値が対応して表示される

#### Scenario: 失敗時の部分表示

- **WHEN** バージョン確認の前に段階が失敗する
- **THEN** それまでに取得済みのラベルと値だけが表示される

#### Scenario: FFmpeg 系の値

- **WHEN** FFmpeg または ffprobe の値に ` Copyright` が含まれる
- **THEN** ` Copyright` 以降を除いた値が表示される

### Requirement: 結果画面の操作と意匠

結果画面は枠なしの全画面に2セルの余白を設け、下端に操作ボタンを表示しなければならない（SHALL）。ボタンはキーとマウスの両方で操作できなければならない（SHALL）。ダウンロード関連の情報を表示してはならない（SHALL NOT）。

#### Scenario: ボタンの表示

- **WHEN** 結果画面が表示される
- **THEN** 下端に「次へ」「戻る」「終了」のボタンが表示される

#### Scenario: ダウンロード情報の非表示

- **WHEN** ダウンロードがまだ始まっていない
- **THEN** yt-dlp のコマンドや出力は結果画面に表示されない
