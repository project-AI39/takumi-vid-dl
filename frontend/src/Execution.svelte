<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import { Card, CardHeader, CardTitle, CardContent } from '$lib/components/ui/card'
  import { Badge } from '$lib/components/ui/badge'
  import { ScrollArea } from '$lib/components/ui/scroll-area'

  interface Props {
    argv: string[]
    onBack?: () => void
  }

  let { argv, onBack }: Props = $props()

  interface LogLine {
    text: string
    stderr: boolean
  }

  let logs = $state<LogLine[]>([])
  let autoScroll = $state(true)
  let showBackToTop = $state(false)
  let viewport: HTMLElement | undefined = $state()

  onMount(() => {
    const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
    let unlisten: (() => void) | null = null

    if (isTauri) {
      ;(async () => {
        try {
          unlisten = await listen<LogLine>('log', (e) => {
            logs = [...logs, e.payload]
            if (autoScroll && viewport) {
              requestAnimationFrame(() => {
                if (viewport) viewport.scrollTop = viewport.scrollHeight
              })
            }
          })
          await invoke('run_ytdlp', { argv })
          showBackToTop = true
        } catch (err) {
          console.error('run_ytdlp failed', err)
          showBackToTop = true
        }
      })()
    } else {
      const mockLines = [
        '2026.12.02.154008',
        '[youtube] VIDEO_ID: Downloading webpage',
        '[download] Destination: video.webm',
        '[download] 100% of 10.00MiB',
        'Download complete.',
      ]
      let i = 0
      const interval = setInterval(() => {
        if (i < mockLines.length) {
          logs = [...logs, { text: mockLines[i], stderr: false }]
          if (autoScroll && viewport) {
            requestAnimationFrame(() => {
              if (viewport) viewport.scrollTop = viewport.scrollHeight
            })
          }
          i++
        } else {
          clearInterval(interval)
          showBackToTop = true
        }
      }, 500)
    }

    return () => {
      if (unlisten) unlisten()
    }
  })

  function handleScroll() {
    if (!viewport) return
    const { scrollTop, scrollHeight, clientHeight } = viewport
    if (scrollTop + clientHeight < scrollHeight - 10) {
      autoScroll = false
    } else {
      autoScroll = true
    }
  }

  function scrollToBottom() {
    if (viewport) viewport.scrollTop = viewport.scrollHeight
    autoScroll = true
  }
</script>

<main class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
  <header class="flex items-center justify-between px-4 py-2 border-b shrink-0">
    <div class="flex items-center gap-2">
      <h1 class="text-sm font-semibold">Execution Log</h1>
    </div>
    <label class="flex items-center gap-2 text-xs text-muted-foreground">
      <input type="checkbox" bind:checked={autoScroll} class="rounded" />
      常に最新行を表示
    </label>
  </header>

  <div class="flex-1 min-h-0 p-3">
    <Card class="h-full">
      <CardContent class="p-0 h-full">
        <div
          class="h-full overflow-y-auto bg-muted rounded-md p-3 font-mono text-xs text-foreground"
          bind:this={viewport}
          onscroll={handleScroll}
        >
          {#each logs as log}
            <div class={log.stderr ? 'text-red-600' : 'text-foreground'}>{log.text}</div>
          {/each}
          {#if logs.length === 0}
            <div class="text-muted-foreground">ログ待機中...</div>
          {/if}
        </div>
      </CardContent>
    </Card>
  </div>

  <footer class="shrink-0 flex justify-end gap-2 px-4 py-2 border-t">
    {#if showBackToTop}
      <Button size="sm" onclick={onBack}>コマンド画面に戻る</Button>
    {/if}
    {#if !autoScroll}
      <Button size="sm" variant="secondary" onclick={scrollToBottom}>↓ 最新へ</Button>
    {/if}
  </footer>
</main>
" path">
D:\mycode\takumi-vid-dl\frontend\src\Execution.svelte