<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import AppShell from '$lib/AppShell.svelte'
  import { ArrowLeft, Folder, FolderOpen, Link, Play, Terminal } from '@lucide/svelte'

  interface Props {
    optionsCommand: string
    onBack: () => void
    onrun?: (argv: string[]) => void
    urls?: string
    outputFolder?: string
  }

  let { optionsCommand, onBack, onrun, urls = $bindable(''), outputFolder = $bindable('') }: Props = $props()

  /** Quote-aware tokenization so preview and execution share the same argv. */
  function tokenize(text: string): string[] {
    const tokens: string[] = []
    let current = ''
    let quote: '"' | "'" | null = null
    for (const ch of text) {
      if (quote) {
        if (ch === quote) quote = null
        else current += ch
      } else if (ch === '"' || ch === "'") {
        quote = ch
      } else if (/\s/.test(ch)) {
        if (current) {
          tokens.push(current)
          current = ''
        }
      } else {
        current += ch
      }
    }
    if (current) tokens.push(current)
    return tokens
  }

  function buildArgv(): string[] {
    const urlLines = urls
      .split(/\n/)
      .map((line) => line.trim())
      .filter(Boolean)
    return [
      ...tokenize(optionsCommand),
      ...(outputFolder ? ['--paths', outputFolder] : []),
      ...urlLines,
    ]
  }

  /** backend `core/layout.rs:ytdlp_asset` の実名と対応する。資産追加時はここも更新する。 */
  const YTDLP_EXE_NAMES = [
    'yt-dlp',
    'yt-dlp.exe',
    'yt-dlp_arm64.exe',
    'yt-dlp_linux',
    'yt-dlp_linux_aarch64',
    'yt-dlp_macos',
  ]

  /** パス付き・引用符除去済みトークンの basename で判定する。 */
  function isYtdlpExe(token: string): boolean {
    const base = token.split(/[/\\]/).pop() ?? token
    return YTDLP_EXE_NAMES.includes(base.toLowerCase())
  }

  /** A directly edited command already contains the executable and the defaults. */
  function finalArgv(): string[] {
    if (!commandEdited) return buildArgv()
    const tokens = tokenize(commandText)
    const first = tokens[0] ?? ''
    return isYtdlpExe(first) ? tokens.slice(1) : tokens
  }

  async function selectFolder() {
    try {
      const folder = await invoke<string | null>('select_folder')
      if (folder) outputFolder = folder
    } catch (e) {
      console.error('select_folder failed', e)
    }
  }

  const urlCount = $derived(urls.split('\n').map((l) => l.trim()).filter(Boolean).length)
  let commandText = $state('')
  let commandEdited = $state(false)

  /** Tauri不可時の推定表示。backend `video::ytdlp_argv` が正本で、こちらはfallback。 */
  function fallbackPreview(argv: string[]): string {
    const has = (flag: string) => argv.some((a) => a === flag || a.startsWith(`${flag}=`))
    const parts = ['yt-dlp']
    if (!has('--js-runtimes') && !argv.includes('--no-js-runtimes')) {
      parts.push('--js-runtimes', 'node:<exe-dir>/.takumi-vid-dl/runtime/node')
    }
    if (!has('--ffmpeg-location')) {
      parts.push('--ffmpeg-location', '<exe-dir>/.takumi-vid-dl/runtime/ffmpeg')
    }
    if (!has('--encoding')) parts.push('--encoding', 'utf-8')
    const wantsTempPaths = !argv.some((a, i) => {
      if (a.startsWith('--paths=')) return a.slice('--paths='.length).includes('temp:')
      if (a === '--paths' || a === '-P') return (argv[i + 1] ?? '').includes('temp:')
      return a.startsWith('-P') && !a.startsWith('--') && a.slice(2).includes('temp:')
    })
    if (wantsTempPaths) parts.push('--paths', 'temp:<exe-dir>/.takumi-vid-dl/tmp/task-<pid>')
    parts.push(...argv)
    return parts.join(' ')
  }

  $effect(() => {
    const argv = buildArgv()
    commandEdited = false
    const timer = setTimeout(async () => {
      const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
      let text: string
      if (isTauri) {
        try {
          text = await invoke<string>('preview_ytdlp_command', { argv })
        } catch (e) {
          console.error('preview_ytdlp_command failed', e)
          text = fallbackPreview(argv)
        }
      } else {
        text = fallbackPreview(argv)
      }
      if (!commandEdited) commandText = text
    }, 100)
    return () => clearTimeout(timer)
  })
</script>

<AppShell step={2} title="URLs">
  <div class="rows run-rows">
    <div class="row out-row">
      <span class="row-icon"><Folder size={12} /></span>
      <div class="input-action">
        <input
          id="output-folder"
          class="input input--mono"
          bind:value={outputFolder}
          placeholder="C: /path/to/output/folder"
          aria-label="Output folder"
        />
        <button class="btn btn--primary btn--icon browse" onclick={selectFolder} title="Select folder" aria-label="Select folder">
          <FolderOpen size={13} />
        </button>
      </div>
    </div>

    <div class="row urls-row">
      <span class="row-icon">
        <Link size={12} />
        <span class="row-count">{urlCount}</span>
      </span>
      <textarea
        id="urls"
        class="input input--mono"
        bind:value={urls}
        placeholder={'https://url/to/video1\nhttps://url/to/video2\nhttps://url/to/video3'}
        aria-label="URLs"
        spellcheck="false"
      ></textarea>
    </div>

    <div class="row cmd-row">
      <span class="row-icon"><Terminal size={12} /></span>
      <textarea
        class="code code-input"
        bind:value={commandText}
        oninput={() => (commandEdited = true)}
        aria-label="Command"
        spellcheck="false"
      ></textarea>
    </div>
  </div>

  {#snippet actions()}
    <button class="btn btn--secondary btn--icon" onclick={onBack} title="Back" aria-label="Back">
      <ArrowLeft size={12} />
    </button>
    <button class="btn btn--primary btn--icon" onclick={() => onrun?.(finalArgv())} title="Run" aria-label="Run">
      <Play size={11} />
    </button>
  {/snippet}
</AppShell>

<style>
  .run-rows {
    display: grid;
    grid-template-rows: auto minmax(0, 2fr) minmax(0, 1fr);
    gap: calc(4px * var(--ui-scale));
  }
  .run-rows .row {
    display: grid;
    grid-template-columns: calc(18px * var(--ui-scale)) minmax(0, 1fr);
    align-items: center;
    gap: calc(8px * var(--ui-scale));
    min-height: 0;
    padding: 0;
  }
  .input-action {
    position: relative;
    min-width: 0;
    height: 100%;
    border-radius: 3px;
    overflow: hidden;
  }
  .input-action .input {
    height: 100%;
    padding-right: calc(30px * var(--ui-scale));
  }
  .input-action .browse {
    position: absolute;
    right: 0;
    top: 0;
    height: 100%;
    border-radius: 0 2px 2px 0;
  }
  .urls-row,
  .cmd-row {
    align-items: stretch;
  }
  .urls-row .row-icon,
  .cmd-row .row-icon {
    align-self: start;
    margin-top: 4px;
  }
  .urls-row .input,
  .cmd-row .code-input {
    height: 100%;
    min-height: 0;
  }
  .cmd-row .code-input {
    max-height: none;
  }
  .out-row {
    align-items: stretch;
  }
</style>
