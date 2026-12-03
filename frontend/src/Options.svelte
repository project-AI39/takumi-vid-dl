<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { Card, CardHeader, CardTitle, CardDescription, CardContent } from '$lib/components/ui/card'
  import { Button } from '$lib/components/ui/button'
  import { Badge } from '$lib/components/ui/badge'
  import { ScrollArea } from '$lib/components/ui/scroll-area'
  import { Circle, Loader2, Check, X, Minus, Download, Server, Cpu, ShieldCheck, Menu, Layers } from '@lucide/svelte'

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

  let command = $state('')
  let options = $state<OptionEntry[]>([])
  let templates = $state<string[]>([])

  let bootstrapDone = $state(true)

  let overlayOpen = $state(false)
  let showList = $state(true)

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
    })()
  })

  function insertTemplate(text: string) {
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

<main class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
  <header class="flex items-center justify-between px-4 py-2 border-b shrink-0">
    <div class="flex items-center gap-2">
      <Download class="size-4 text-primary" />
      <h1 class="text-sm font-semibold">匠 video downloader</h1>
    </div>
    <div class="flex items-center gap-1">
      <span class="text-xs text-muted-foreground">Options</span>
    </div>
  </header>

  <div class="flex-1 min-h-0 flex flex-col gap-2 p-3">
    <div class="flex items-center justify-between">
      <span class="text-sm font-medium">コマンド</span>
      <div class="flex gap-1">
        <Button variant="outline" size="sm" onclick={openList} title="オプション一覧">
          <Menu class="size-3.5" />
        </Button>
        <Button variant="outline" size="sm" onclick={openTpl} title="テンプレート">
          <Layers class="size-3.5" />
        </Button>
      </div>
    </div>
    <textarea
      class="flex-1 w-full min-h-0 bg-card border border-border rounded-md p-2 font-mono text-xs text-foreground resize-none outline-none focus:ring-1 focus:ring-primary"
      bind:value={command}
      placeholder="ここに複数行のコマンドを入力..."
    ></textarea>
    <div class="flex justify-end">
      <Button size="sm" onclick={() => {
        if (!bootstrapDone && !confirm('bootstrap が未完了です。続行しますか?')) return
        if (onnext) onnext(command)
      }}>
        次へ →
      </Button>
    </div>
  </div>

  <!-- overlay -->
  {#if overlayOpen}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="fixed inset-0 bg-black/50 flex items-center justify-center p-3 sm:p-6 z-10"
      role="button"
      tabindex="0"
      onclick={() => (overlayOpen = false)}
      onkeydown={(e) => { if (e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') overlayOpen = false }}
    >
      <div
        class="flex flex-col w-full max-w-[min(90vw,800px)] h-[min(80vh,600px)] rounded-lg overflow-hidden shadow-2xl bg-card"
        onclick={(e) => e.stopPropagation()}
      >
        {#if showList}
          <div class="flex flex-col flex-1 min-h-0 p-3">
            <div class="font-bold mb-2 text-sm">スクロールリスト</div>
            <ScrollArea class="flex-1">
              <div class="flex flex-col">
                {#each options as opt}
                  <div class="flex items-start justify-between gap-2 px-2 py-1.5 border-b border-border hover:bg-muted/50">
                    <div class="flex-1 min-w-0 flex flex-col gap-0.5">
                      <div class="text-xs font-bold font-mono">{opt.metavar ? `--${opt.long} ${opt.metavar}` : `--${opt.long}`}</div>
                      <div class="text-[10px] font-normal leading-tight text-muted-foreground whitespace-pre-wrap">{opt.description.join(' ')}</div>
                    </div>
                    <Button size="sm" variant="secondary" onclick={() => insertOption(opt)}>✓</Button>
                  </div>
                {/each}
              </div>
            </ScrollArea>
          </div>
        {:else}
          <div class="flex flex-col flex-1 min-h-0 p-3">
            <div class="font-bold mb-2 text-sm">myテンプレート ({templates.length}件)</div>
            <ScrollArea class="flex-1">
              <div class="flex flex-col">
                {#each templates as tpl}
                  <div class="flex items-start justify-between gap-2 px-2 py-1.5 border-b border-border hover:bg-muted/50">
                    <span class="flex-1 text-xs font-normal leading-tight whitespace-pre-wrap">{tpl}</span>
                    <Button size="sm" variant="secondary" onclick={() => insertTemplate(tpl)}>✓</Button>
                  </div>
                {/each}
                {#if templates.length === 0}
                  <div class="px-2 py-3 text-xs text-muted-foreground">テンプレートがありません</div>
                {/if}
              </div>
            </ScrollArea>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</main>
" path">
D:\mycode\takumi-vid-dl\frontend\src\Options.svelte