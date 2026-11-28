# Design

## Context

動機とスコープは `proposal.md` を参照。決定済みの事実は次のとおり。

- yt-dlp の形式は `yt-dlp [OPTIONS] [--] URL [URL...]`（`docs/yt-dlp_README.md:300`）。`--` 以降は URL として扱われる
- `src/cli.rs` は URL 先頭固定と `--` 区切りを要求し、`src/video.rs` がユーザー引数の末尾へ URL を追加している
- `src/infra/process.rs` は配置済み ffmpeg を PATH 先頭へ置くだけで、ランタイムを明示指定していない
- yt-dlp の ffmpeg / ffprobe 指定は `--ffmpeg-location PATH` の1つだけ。`--ffprobe-location` は存在せず、指定した場所から両方を解決する（`yt-dlp --help` で確認）
- `src/core/versions.rs` は ffmpeg と ffprobe を同じ `runtime/ffmpeg/` に配置している
- yt-dlp の JS ランタイムは既定で deno のみ有効。Node.js は明示的な `--js-runtimes` が必要（`docs/yt-dlp_README.md:367-383`）
- `--js-runtimes` は追加型で優先度が固定（deno > node > quickjs > bun）。後勝ちではなく、`--no-js-runtimes` でクリアする
- 実機で `yt-dlp <URL> --list-extractors` は exit 0、`yt-dlp <URL> -- --list-extractors` は `--list-extractors` を URL 扱いにして失敗した
- `std::env::args()` は不正 Unicode で panic する。`args_os()` は `OsString` として無損失で返す

## Goals / Non-Goals

**Goals:**

- yt-dlp の argv を CLI からそのまま渡し、自前の入力解釈を zero にする
- 引数を `OsString` のまま保持し、文字エンコーディングに依存せず yt-dlp へ届ける
- 配置済み Node.js と ffmpeg / ffprobe を既定で使いつつ、ユーザー指定があればそれを優先する

**Non-Goals:**

- 旧 `<URL> -- <argv...>` 形式の互換（BREAKING として廃止）
- bootstrap 8段階、UI パネル、バージョン表示、`cli-foundation` の変更
- **出力側の堅実化（いわゆる案2）**: `LineSink` のバイト列化、ANSI 除去、非 UTF-8 出力の保持は今回やらない。外部挙動を変えるため spec 判断が必要で、実ダウンロード確認後に別 change として起案する
- `-U` / `--update-to` など yt-dlp 自身を更新するオプションのブロック（YAGNI。state との不整合は既知として受け入れる）

## Decisions

### 1. argv は `OsString` で素通しする

`std::env::args_os()` で取得し、`Vec<OsString>` のまま `Command::args()` へ渡す。

- 代替案: 現状の `std::env::args()` → 不正 UTF-8 / 不正サロゲートで panic する。bootstrap 前に落ちるので却下
- 代替案: `to_string_lossy()` で `String` に戻す → 値が U+FFFD に壊れる。フラグ名の検出には使うが、値の保持には使わない
- 代替案: シェル文字列に組み直す → クォート・split・glob の二重解釈が起きる。既存方針どおり禁止
- Windows では Rust が `GetCommandLineW` を CRT 規則で分割し、`Command::arg()` が同じ規則で再 quote する。yt-dlp は Python の wide API を使うので規則は整合する

### 2. 完全パースルーとし、旧形式は廃止する

`Args` は `url` / `ytdlp_args` を持たず、`argv: Vec<OsString>` と `wants_js_default` / `wants_ffmpeg_default` の2つの判定値だけを持つ。`--` も含めて yt-dlp へ渡す。

- 代替案: 区切り `--` だけを取り除く互換シム → 特殊処理が残り、「yt-dlp と同じ」という契約が曖昧になる。却下
- 代替案: 旧形式をエラーで案内 → 自前解釈が復活する。却下
- 旧形式は README と spec の例を更新して移行する

### 3. 引数なしは bootstrap のみを維持する

`has_url()` を `argv.is_empty()` に置き換える。`cli-foundation` の契約は変更しない。

### 4. ランタイム既定値は「無指定のときだけ」注入する

ユーザー argv を走査し、次の2系統を独立的に判定する。

- JavaScript: `--js-runtimes` / `--js-runtimes=...` / `--no-js-runtimes` が無ければ `--js-runtimes node:<node_dir>` を追加する
- ffmpeg / ffprobe: `--ffmpeg-location` / `--ffmpeg-location=...` が無ければ `--ffmpeg-location <ffmpeg_dir>` を追加する。yt-dlp に `--ffprobe-location` は無く、1つのディレクトリで両方を解決する

- 走査は ASCII フラグ名のみを `to_string_lossy()` で比較し、値は `OsString` のまま保持する
- 最初の `--` で走査を終了する（以降は yt-dlp が URL として扱う）
- 既定値の構築は `OsString` の `push` で行い、不正バイトを含む実行パスにも耐える
- `--ffmpeg-location` にはクリアフラグが無い。無効化したい場合はユーザーが空値を渡すものとし、専用処理は入れない
- PATH は残すので、ユーザー指定や既定値が使えない場合のフォールバックになる
- 代替案: 常に注入 → JS は追加型で優先度が固定され、ユーザー指定が勝たない。却下
- 代替案: ffmpeg と ffprobe を別フラグで指定 → yt-dlp にオプションが無い。却下
- 代替案: `--js-runtime node|bun` のような独自フラグ → 独自構文が増える。YAGNI で却下

### 5. 単一値オプションと追加型オプションを混同しない

既定値はユーザー argv の**前方**に置くだけで、ユーザー引数は並べ替えない。単一値オプション（`--ffmpeg-location` / `-o` / `--proxy` など）は後勝ちでユーザー指定が勝つ。追加型オプション（`--js-runtimes` / `--plugin-dirs` / `--remote-components` / `--config-locations` など）は蓄積され優先度が固定されるため、真に上書きするには yt-dlp の `--no-*` クリアフラグが必要である。README にこの違いを記載する。

## Risks / Trade-offs

- [設定ファイル内の `--js-runtimes` / `--ffmpeg-location` は argv に現れず検出できない] → 「検出はコマンドライン引数のみ」と README / spec に明記する
- [ffmpeg と ffprobe を個別に指定できない] → yt-dlp に個別オプションが無いため、同一ディレクトリを `--ffmpeg-location` で指定する契約と明記する
- [`--color always` を渡すと spec の ANSI 禁止に反する可能性] → オフライン確認では ESC は未検出。実ダウンロードで確認し、必要なら別 change で出力側を堅実化する
- [旧形式から移行できないユーザーがいる] → README と spec の例を更新し、BREAKING として告知する
- [不正 UTF-8 引数のクロスプラットフォーム検証が難しい] → Unix はバイト列、Windows は不正サロゲートをテストデータとして使い、panic せず渡ることを確認する
- [`-U` が bootstrap 管理外の yt-dlp を更新する] → 今回はブロックせず、state 不整合の可能性を受け入れる

## Migration Plan

1. S1: CLI 入力境界と download の argv 構築を `OsString` 化し、JS と ffmpeg の2系統の既定値注入と scripted runner のテスト、spec 対応を更新する。ゲート: fmt / build / test / validate
2. S2: README と spec 例を yt-dlp 形式へ更新し、非 TTY / TTY / 引数なし起動の実確認を行う。ゲート: ANSI・bare CR なし、引数なしの比較行一致、TTY 表示が従来どおり

各 step は1 commit とし、ゲート失敗時はその commit を revert する。実ダウンロードの受入はユーザー確認に委ねる。

## Open Questions

なし。出力側の堅実化は保留項目として Non-Goals / Risks に記録済みで、今回の追加判断を必要としない。
