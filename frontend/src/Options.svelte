<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'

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
  let bootstrapDone = $state(false)
  let navMsg = $state('')

  // overlay state
  let overlayOpen = $state(false)
  let showList = $state(true) // true = preset list, false = template list

  // virtual scroll state for templates
  const ITEM_HEIGHT = 54
  let vScrollTop = $state(0)
  let vViewHeight = $state(150)
  let vViewport: HTMLElement | undefined = $state()

  const totalItems = $derived(templates.length || 1000)
  const startIndex = $derived(Math.max(0, Math.floor(vScrollTop / ITEM_HEIGHT) - 2))
  const endIndex = $derived(Math.min(totalItems - 1, Math.ceil((vScrollTop + vViewHeight) / ITEM_HEIGHT) + 2))
  const visibleTemplates = $derived(
    Array.from({ length: Math.max(0, endIndex - startIndex + 1) }, (_, i) => startIndex + i)
  )

  $effect(() => {
    if (vViewport) {
      vViewHeight = vViewport.clientHeight || 150
    }
  })

  onMount(async () => {
    const unlisten = await listen('progress', () => {})
    const doneUnlisten = await listen('bootstrap-done', () => {
      bootstrapDone = true
    })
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

  function closeAndInsert(text: string) {
    if (!text.trim()) return
    command = command + (command ? '\n' : '') + text
    overlayOpen = false
  }

  function openList() {
    showList = true
    overlayOpen = true
  }

  function openTpl() {
    showList = false
    overlayOpen = true
  }

  function insertOption(opt: OptionEntry) {
    const flag = `--${opt.long}`
    const placeholder = opt.metavar ? ` <${opt.metavar}>` : ''
    command = command + (command ? ' ' : '') + flag + placeholder
    overlayOpen = false
  }
</script>

<main class="min-h-screen flex flex-col gap-4 p-6 bg-slate-100">
  <div class="flex flex-col gap-2 flex-1">
    <div class="flex justify-between items-center">
      <span class="font-bold">コマンド</span>
      <div class="flex gap-2">
        <button
          class="w-9 h-8 rounded bg-blue-700 text-white font-bold flex items-center justify-center hover:bg-blue-800"
          title="スクロールリストを開く"
          onclick={openList}
        >☰</button>
        <button
          class="w-9 h-8 rounded bg-green-700 text-white font-bold flex items-center justify-center hover:bg-green-800"
          title="myテンプレートを開く"
          onclick={openTpl}
        >⧉</button>
      </div>
    </div>
    <textarea
      class="flex-1 w-full bg-white/70 border border-slate-300 rounded-md p-2.5 font-mono text-sm text-slate-800 resize-none outline-none"
      bind:value={command}
      placeholder="ここに複数行のコマンドを入力..."
    ></textarea>
    <div class="flex justify-between items-center">
      <button
        class="w-12 h-9 rounded bg-slate-400 text-white font-bold flex items-center justify-center hover:bg-slate-500 disabled:opacity-50"
        title="戻る"
        disabled={!bootstrapDone}
        onclick={() => (navMsg = 'back')}
      >←</button>
      <button
        class="w-12 h-9 rounded bg-blue-600 text-white font-bold flex items-center justify-center hover:bg-blue-700 disabled:opacity-50"
        title="次に進む"
        disabled={!bootstrapDone}
        onclick={() => (navMsg = 'next')}
      >→</button>
    </div>
    {#if navMsg}
      <p class="text-xs text-slate-500">nav: {navMsg}</p>
    {/if}
  </div>

  <!-- overlay -->
  {#if overlayOpen}
    <div
      class="fixed inset-0 bg-slate-900/50 flex items-center justify-center p-6 z-10"
      onclick={() => (overlayOpen = false)}
    >
      <div
        class="flex flex-col w-full max-w-3xl h-[70vh] rounded-lg overflow-hidden shadow-2xl"
        onclick={(e) => e.stopPropagation()}
      >
        {#if showList}
          <!-- preset list panel -->
          <div class="flex flex-col flex-1 min-h-0 p-3 bg-sky-100 text-sky-800">
            <div class="font-bold mb-1">スクロールリスト</div>
            <div class="flex-1 overflow-y-auto mt-1.5 bg-white/50 rounded">
              {#each options as opt, i}
                <div class="flex items-center justify-between gap-2 px-2.5 py-2 border-b border-sky-700/15 hover:bg-white/85">
                  <div class="flex-1 min-w-0 flex flex-col gap-0.5">
                    <div class="text-xs font-bold">{opt.metavar ? `--${opt.long} ${opt.metavar}` : `--${opt.long}`}</div>
                    <div class="text-xs font-normal leading-tight text-sky-900 whitespace-pre-wrap">{opt.description.join(' ')}</div>
                  </div>
                  <button
                    class="bg-sky-700 text-white rounded px-2.5 py-1.5 text-xs font-bold whitespace-nowrap shrink-0 hover:bg-sky-800"
                    title="確定"
                    onclick={() => insertOption(opt)}
                  >✓</button>
                </div>
              {/each}
            </div>
          </div>
        {:else}
          <!-- template list panel (virtualized) -->
          <div class="flex flex-col flex-1 min-h-0 p-3 bg-green-100 text-green-800">
            <div class="font-bold mb-1">myテンプレート ({templates.length || 1000}件 仮想スクロール)</div>
            <div
              class="flex-1 overflow-y-auto mt-1.5 bg-white/50 rounded relative"
              bind:this={vViewport}
              onscroll={(e) => (vScrollTop = (e.target as HTMLElement).scrollTop)}
            >
              <div style="height: {totalItems * ITEM_HEIGHT}px; position: relative; width: 100%;">
                {#each visibleTemplates as i}
                  <div
                    class="absolute left-0 right-0 px-2.5 py-1.5 border-b border-green-700/15 flex items-center justify-between gap-2 hover:bg-white/85"
                    style="top: {i * ITEM_HEIGHT}px; height: {ITEM_HEIGHT}px;"
                  >
                    <span class="flex-1 text-xs font-normal leading-tight overflow-hidden" style="-webkit-line-clamp: 2; display: -webkit-box; -webkit-box-orient: vertical;">
                      {templates[i] ?? `[テンプレート #${i + 1}] 複数行のコマンド定義サンプルです。\n実行オプション: --mode=fast --target=item_${i + 1}`}</span>
                    <button
                      class="bg-green-700 text-white rounded px-2.5 py-1.5 text-xs font-bold whitespace-nowrap shrink-0 hover:bg-green-800"
                      title="確定"
                      onclick={() => insertTemplate(templates[i] ?? `[テンプレート #${i + 1}] ...`)}
                    >✓</button>
                  </div>
                {/each}
              </div>
            </div>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</main>
