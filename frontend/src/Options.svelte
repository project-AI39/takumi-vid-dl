<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'

  interface OptionEntry {
    section: string
    short: string | null
    long: string
    metavar: string | null
    description: string[]
  }

  let command = $state('')
  let options = $state<OptionEntry[]>([])
  let templates = $state<string[]>([])
  let showOptions = $state(false)
  let showTemplates = $state(false)
  let bootstrapDone = $state(false)
  let navMsg = $state('')

  // bootstrap 完了を監視 (tauri event)
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'

  onMount(async () => {
    const unlisten = await listen('progress', (e: any) => {
      const p = e.payload
      if (p && (p.Finished !== undefined || p.DownloadFinished !== undefined)) {
        // bootstrap finished when we receive Finished event
      }
    })
    const doneUnlisten = await listen('bootstrap-done', () => {
      bootstrapDone = true
    })
    // fetch options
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
    return () => {
      unlisten()
      doneUnlisten()
    }
  })

  function insertOption(opt: OptionEntry) {
    const flag = `--${opt.long}`
    const placeholder = opt.metavar ? ` <${opt.metavar}>` : ''
    command = command + (command ? ' ' : '') + flag + placeholder
    showOptions = false
  }

  function insertTemplate(tpl: string) {
    command = command + (command ? '\n' : '') + tpl
    showTemplates = false
  }
</script>

<main class="min-h-screen flex flex-col gap-4 p-6">
  <h1 class="text-2xl font-bold">Options</h1>

  <div class="flex flex-col gap-2">
    <label class="text-sm font-medium">Command</label>
    <textarea
      class="w-full h-32 border rounded p-2 font-mono text-sm"
      bind:value={command}
      placeholder="yt-dlp ..."
    ></textarea>
    <div class="flex gap-2">
      <Button variant="outline" onclick={() => (showOptions = true)}>☰ Options</Button>
      <Button variant="outline" onclick={() => (showTemplates = true)}>⧉ Templates</Button>
      <div class="flex-1"></div>
      <Button variant="secondary" disabled={!bootstrapDone} onclick={() => (navMsg = 'back')}>←</Button>
      <Button disabled={!bootstrapDone} onclick={() => (navMsg = 'next')}>→</Button>
    </div>
    {#if navMsg}
      <p class="text-xs text-muted-foreground">nav: {navMsg}</p>
    {/if}
  </div>

  {#if showOptions}
    <div
      class="fixed inset-0 bg-black/50 flex items-center justify-center p-6 z-50"
      onclick={() => (showOptions = false)}
    >
      <div
        class="bg-white rounded-lg w-full max-w-3xl h-[70vh] flex flex-col p-4 gap-2"
        onclick={(e) => e.stopPropagation()}
      >
        <h2 class="text-lg font-semibold">yt-dlp options</h2>
        <div class="flex-1 overflow-y-auto border rounded">
          {#each options as opt}
            <div class="flex items-start justify-between gap-2 p-2 border-b hover:bg-gray-50">
              <div class="flex-1 min-w-0">
                <div class="font-mono text-sm font-bold">{opt.metavar ? `--${opt.long} ${opt.metavar}` : `--${opt.long}`}</div>
                <div class="text-xs text-gray-600 whitespace-pre-wrap">{opt.description.join(' ')}</div>
              </div>
              <Button size="sm" onclick={() => insertOption(opt)}>✓</Button>
            </div>
          {/each}
        </div>
        <Button variant="outline" onclick={() => (showOptions = false)}>Close</Button>
      </div>
    </div>
  {/if}

  {#if showTemplates}
    <div
      class="fixed inset-0 bg-black/50 flex items-center justify-center p-6 z-50"
      onclick={() => (showTemplates = false)}
    >
      <div
        class="bg-white rounded-lg w-full max-w-3xl h-[70vh] flex flex-col p-4 gap-2"
        onclick={(e) => e.stopPropagation()}
      >
        <h2 class="text-lg font-semibold">Templates</h2>
        <div class="flex-1 overflow-y-auto border rounded">
          {#each templates as tpl}
            <div class="flex items-start justify-between gap-2 p-2 border-b hover:bg-gray-50">
              <div class="flex-1 min-w-0 text-sm whitespace-pre-wrap">{tpl}</div>
              <Button size="sm" onclick={() => insertTemplate(tpl)}>✓</Button>
            </div>
          {/each}
        </div>
        <Button variant="outline" onclick={() => (showTemplates = false)}>Close</Button>
      </div>
    </div>
  {/if}
</main>