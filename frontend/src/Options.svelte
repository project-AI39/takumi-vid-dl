<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { openUrl } from '@tauri-apps/plugin-opener'
  import { onMount } from 'svelte'
  import AppShell from '$lib/components/layout/AppShell.svelte'
  import { ArrowRight, ExternalLink, Layers, List, Plus, Search, X } from '@lucide/svelte'

  interface Props {
    onnext?: (command: string) => void
  }

  let { onnext }: Props = $props()

  interface OptionEntry {
    section: string
    short: string | null
    long: string
    metavar: string | null
    description: string[]
  }

  const DOCS_URL = 'https://github.com/yt-dlp/yt-dlp'

  async function openDocs(event: MouseEvent) {
    event.preventDefault()
    try {
      await openUrl(DOCS_URL)
    } catch (e) {
      console.error('openUrl failed', e)
      window.open(DOCS_URL, '_blank', 'noopener,noreferrer')
    }
  }

  let command = $state('')
  let options = $state<OptionEntry[]>([])
  let templates = $state<string[]>([])
  let templatePath = $state('<exe-dir>/.takumi-vid-dl/templates.txt')

  let overlayOpen = $state(false)
  let showList = $state(true)
  let query = $state('')

  $effect(() => {
    if (!overlayOpen) return
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') overlayOpen = false
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })

  const keyword = $derived(query.trim().toLowerCase())
  const filteredOptions = $derived(
    keyword
      ? options.filter((o) => `--${o.long} ${o.description.join(' ')}`.toLowerCase().includes(keyword))
      : options,
  )
  const filteredTemplates = $derived(
    keyword ? templates.filter((t) => t.toLowerCase().includes(keyword)) : templates,
  )

  onMount(() => {
    ;(async () => {
      try {
        options = await invoke<OptionEntry[]>('fetch_ytdlp_help')
      } catch (e) {
        console.error('fetch_ytdlp_help failed', e)
      }
      try {
        templates = await invoke<string[]>('load_templates')
      } catch (e) {
        console.error('load_templates failed', e)
      }
      try {
        templatePath = await invoke<string>('template_path')
      } catch (e) {
        console.error('template_path failed', e)
      }
    })()
  })

  function insertTemplate(text: string) {
    if (!text.trim()) return
    command = command + (command ? '\n' : '') + text
    overlayOpen = false
  }

  function open(list: boolean) {
    showList = list
    query = ''
    overlayOpen = true
  }

  function insertOption(opt: OptionEntry) {
    const flag = `--${opt.long}`
    const placeholder = opt.metavar ? ` <${opt.metavar}>` : ''
    command = command + (command ? ' ' : '') + flag + placeholder
    overlayOpen = false
  }
</script>

<AppShell step={1} title="OPTIONS">
  <div class="command-wrap">
    <a class="docs-link" href={DOCS_URL} target="_blank" rel="noreferrer" onclick={openDocs}>
      <ExternalLink size={11} /> <span>yt-dlp DOCS</span>
    </a>
    <textarea
      class="input input--mono command-input"
      bind:value={command}
      placeholder="--no-playlist -f best -o &quot;%(title)s.%(ext)s&quot;"
      aria-label="Command"
      spellcheck="false"
    ></textarea>
  </div>

  {#snippet actions()}
    <button class="btn btn--secondary btn--icon" onclick={() => open(true)} title="Insert" aria-label="Insert">
      <List size={12} />
    </button>
    <button class="btn btn--primary btn--icon" onclick={() => onnext?.(command)} title="Next" aria-label="Next">
      <ArrowRight size={12} />
    </button>
  {/snippet}
</AppShell>

{#if overlayOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="modal-backdrop"
    onclick={() => (overlayOpen = false)}
    onkeydown={(e) => {
      if (e.key === 'Escape') overlayOpen = false
    }}
    role="presentation"
  >
    <div
      class="modal"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      aria-label={showList ? 'Options' : 'Templates'}
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        if (e.key === 'Escape') overlayOpen = false
      }}
    >
      <div class="modal-head">
        <div class="modal-tabs">
          <button class="modal-tab" class:is-active={showList} onclick={() => open(true)} title="Options" aria-label="Options">
            <List size={12} /> <span>OPTIONS</span>
          </button>
          <button class="modal-tab" class:is-active={!showList} onclick={() => open(false)} title="Templates" aria-label="Templates">
            <Layers size={12} /> <span>TEMPLATES</span>
          </button>
        </div>
        <button class="btn btn--icon" onclick={() => (overlayOpen = false)} title="Close" aria-label="Close">
          <X size={12} />
        </button>
      </div>

      <div class="modal-search">
        <div class="modal-search-wrap">
          <Search size={12} />
          <input class="input" bind:value={query} placeholder="Search" aria-label="Search" />
        </div>
      </div>

      <div class="modal-list win-scroll">
        {#if showList}
          {#each filteredOptions as opt}
            <div class="modal-row">
              <div class="modal-row-main">
                <div class="modal-row-title">--{opt.long}{opt.metavar ? ` <${opt.metavar}>` : ''}</div>
                <div class="modal-row-desc">{opt.description.join(' ')}</div>
              </div>
              <button class="btn btn--primary btn--icon" onclick={() => insertOption(opt)} title="Add" aria-label="Add">
                <Plus size={12} />
              </button>
            </div>
          {:else}
            <div class="modal-empty">No options</div>
          {/each}
        {:else}
          {#each filteredTemplates as tpl}
            <div class="modal-row">
              <div class="modal-row-main">
                <div class="modal-row-desc">{tpl}</div>
              </div>
              <button class="btn btn--primary btn--icon" onclick={() => insertTemplate(tpl)} title="Add" aria-label="Add">
                <Plus size={12} />
              </button>
            </div>
          {:else}
            <div class="modal-empty guidance">
              <div class="guidance-path">{templatePath}</div>
              <div class="guidance-rule">one template per line · '#' = comment</div>
              <pre class="guidance-example">--no-playlist -f best
-o "%(title)s.%(ext)s"</pre>
            </div>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .command-wrap {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    gap: calc(3px * var(--ui-scale));
  }
  .docs-link {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    flex: 0 0 auto;
    gap: calc(4px * var(--ui-scale));
    color: var(--accent);
    font-size: calc(10px * var(--ui-scale));
    font-weight: 700;
    text-decoration: none;
  }
  .docs-link:hover {
    text-decoration: underline;
  }
  .command-input {
    flex: 1 1 auto;
    height: auto;
    min-height: 0;
  }
</style>
